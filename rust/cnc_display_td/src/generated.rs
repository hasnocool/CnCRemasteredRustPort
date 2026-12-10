use std::ffi::{c_char, c_void};
pub unsafe fn Mem_Copy_0(
    mut dst: *mut c_void,
    mut src: *const c_void,
    mut size: i64,
) -> *mut c_void {
    {
        let mut __tmp_0 = { (size as usize) };
        if __tmp_0 != 0 {
            ::std::ptr::copy_nonoverlapping(src, dst, __tmp_0)
        }
        dst
    };
    return (dst);
}
pub type ColorType = u16;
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
pub const ColorType_COLOR_PADDING: ColorType = 4096;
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
pub const RTTIType_RTTI_COUNT: RTTIType = 25;
pub type ZoneType = c_char;
pub const ZoneType_ZONE_CORE: ZoneType = 0;
pub const ZoneType_ZONE_NORTH: ZoneType = 1;
pub const ZoneType_ZONE_EAST: ZoneType = 2;
pub const ZoneType_ZONE_SOUTH: ZoneType = 3;
pub const ZoneType_ZONE_WEST: ZoneType = 4;
pub const ZoneType_ZONE_COUNT: ZoneType = 5;
pub const ZoneType_ZONE_FIRST: ZoneType = 0;
pub const ZoneType_ZONE_NONE: ZoneType = -1;
pub type MZoneType = u8;
pub const MZoneType_MZONE_NORMAL: MZoneType = 0;
pub const MZoneType_MZONE_CRUSHER: MZoneType = 1;
pub const MZoneType_MZONE_DESTROYER: MZoneType = 2;
pub const MZoneType_MZONE_WATER: MZoneType = 3;
pub const MZoneType_MZONE_COUNT: MZoneType = 4;
pub const MZoneType_MZONE_FIRST: MZoneType = 0;
pub type HousesType = c_char;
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
pub unsafe fn operator_inc_1(ht: *mut HousesType) -> HousesType {
    (*ht) = ((((*ht) as i32) + (1)) as HousesType);
    return (*ht);
}
pub unsafe fn operator_post_inc_2(ht: *mut HousesType, mut _a1: i32) -> HousesType {
    let mut o: HousesType = (*ht);
    (*ht) = ((((*ht) as i32) + (1)) as HousesType);
    return o;
}
pub type LayerType = c_char;
pub const LayerType_LAYER_NONE: LayerType = -1;
pub const LayerType_LAYER_GROUND: LayerType = 0;
pub const LayerType_LAYER_AIR: LayerType = 1;
pub const LayerType_LAYER_TOP: LayerType = 2;
pub const LayerType_LAYER_COUNT: LayerType = 3;
pub const LayerType_LAYER_FIRST: LayerType = 0;
pub const LayerType_LAYER_SURFACE: LayerType = 0;
pub unsafe fn operator_inc_3(mut n: *mut LayerType) -> LayerType {
    (*n) = ((((*n) as i32) + (1)) as LayerType);
    return (*n);
}
pub unsafe fn operator_post_inc_4(mut n: *mut LayerType, mut _a1: i32) -> LayerType {
    let mut o: LayerType = (*n);
    (unsafe {
        let _n: *mut LayerType = n;
        operator_inc_3(_n)
    });
    return o;
}
pub type SpecialWeaponType = c_char;
pub const SpecialWeaponType_SPC_NONE: SpecialWeaponType = 0;
pub const SpecialWeaponType_SPC_ION_CANNON: SpecialWeaponType = 1;
pub const SpecialWeaponType_SPC_NUCLEAR_BOMB: SpecialWeaponType = 2;
pub const SpecialWeaponType_SPC_AIR_STRIKE: SpecialWeaponType = 3;
pub const SpecialWeaponType_SPC_COUNT: SpecialWeaponType = 4;
pub const SpecialWeaponType_SPC_FIRST: SpecialWeaponType = 0;
pub const SpecialWeaponType_SPC_ANY: SpecialWeaponType = 1;
pub type TheaterType = c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_DESERT: TheaterType = 0;
pub const TheaterType_THEATER_JUNGLE: TheaterType = 1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 2;
pub const TheaterType_THEATER_WINTER: TheaterType = 3;
pub const TheaterType_THEATER_COUNT: TheaterType = 4;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
pub unsafe fn operator_inc_5(mut n: *mut TheaterType) -> TheaterType {
    (*n) = ((((*n) as i32) + (1)) as TheaterType);
    return (*n);
}
pub unsafe fn operator_post_inc_6(mut n: *mut TheaterType, mut _a1: i32) -> TheaterType {
    let mut o: TheaterType = (*n);
    (unsafe {
        let _n: *mut TheaterType = n;
        operator_inc_5(_n)
    });
    return o;
}
pub type OverlayType = c_char;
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
pub const OverlayType_OVERLAY_FLAG_SPOT: OverlayType = 19;
pub const OverlayType_OVERLAY_WOOD_CRATE: OverlayType = 20;
pub const OverlayType_OVERLAY_STEEL_CRATE: OverlayType = 21;
pub const OverlayType_OVERLAY_FENCE: OverlayType = 22;
pub const OverlayType_OVERLAY_WATER_CRATE: OverlayType = 23;
pub const OverlayType_OVERLAY_COUNT: OverlayType = 24;
pub const OverlayType_OVERLAY_FIRST: OverlayType = 0;
pub type SmudgeType = c_char;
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
pub type LandType = c_char;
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
pub type SpeedType = c_char;
pub const SpeedType_SPEED_NONE: SpeedType = -1;
pub const SpeedType_SPEED_FOOT: SpeedType = 0;
pub const SpeedType_SPEED_TRACK: SpeedType = 1;
pub const SpeedType_SPEED_WHEEL: SpeedType = 2;
pub const SpeedType_SPEED_WINGED: SpeedType = 3;
pub const SpeedType_SPEED_FLOAT: SpeedType = 4;
pub const SpeedType_SPEED_COUNT: SpeedType = 5;
pub const SpeedType_SPEED_FIRST: SpeedType = 0;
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
pub type GameType = u32;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_MODEM: GameType = 1;
pub const GameType_GAME_NULL_MODEM: GameType = 2;
pub const GameType_GAME_IPX: GameType = 3;
pub const GameType_GAME_INTERNET: GameType = 4;
pub const GameType_GAME_GLYPHX_MULTIPLAYER: GameType = 5;
pub type TemplateType = u16;
pub const TemplateType_TEMPLATE_CLEAR1: TemplateType = 0;
pub const TemplateType_TEMPLATE_WATER: TemplateType = 1;
pub const TemplateType_TEMPLATE_BRIDGE_1A: TemplateType = 100;
pub const TemplateType_TEMPLATE_BRIDGE_1B: TemplateType = 101;
pub const TemplateType_TEMPLATE_BRIDGE_1C: TemplateType = 102;
pub const TemplateType_TEMPLATE_BRIDGE_2A: TemplateType = 103;
pub const TemplateType_TEMPLATE_BRIDGE_2B: TemplateType = 104;
pub const TemplateType_TEMPLATE_BRIDGE_2C: TemplateType = 105;
pub const TemplateType_TEMPLATE_BRIDGE_3A: TemplateType = 106;
pub const TemplateType_TEMPLATE_BRIDGE_3B: TemplateType = 107;
pub const TemplateType_TEMPLATE_BRIDGE_3C: TemplateType = 108;
pub const TemplateType_TEMPLATE_BRIDGE_3D: TemplateType = 109;
pub const TemplateType_TEMPLATE_BRIDGE_3E: TemplateType = 110;
pub const TemplateType_TEMPLATE_BRIDGE_3F: TemplateType = 111;
pub const TemplateType_TEMPLATE_BRIDGE1: TemplateType = 120;
pub const TemplateType_TEMPLATE_BRIDGE1D: TemplateType = 121;
pub const TemplateType_TEMPLATE_BRIDGE2: TemplateType = 122;
pub const TemplateType_TEMPLATE_BRIDGE2D: TemplateType = 123;
pub const TemplateType_TEMPLATE_BRIDGE1H: TemplateType = 124;
pub const TemplateType_TEMPLATE_BRIDGE2H: TemplateType = 125;
pub const TemplateType_TEMPLATE_COUNT: TemplateType = 200;
pub const TemplateType_TEMPLATE_NONE: TemplateType = 65535;
pub const TemplateType_TEMPLATE_FIRST: TemplateType = 0;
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
pub const ActionType_ACTION_ION: ActionType = 16;
pub const ActionType_ACTION_NUKE_BOMB: ActionType = 17;
pub const ActionType_ACTION_AIR_STRIKE: ActionType = 18;
pub const ActionType_ACTION_GUARD_AREA: ActionType = 19;
pub const ActionType_ACTION_TOGGLE_PRIMARY: ActionType = 20;
pub const ActionType_ACTION_NO_DEPLOY: ActionType = 21;
pub const ActionType_ACTION_COUNT: ActionType = 22;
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
pub const MouseType_MOUSE_ION_CANNON: MouseType = 29;
pub const MouseType_MOUSE_NUCLEAR_BOMB: MouseType = 30;
pub const MouseType_MOUSE_AIR_STRIKE: MouseType = 31;
pub const MouseType_MOUSE_DEMOLITIONS: MouseType = 32;
pub const MouseType_MOUSE_AREA_GUARD: MouseType = 33;
pub const MouseType_MOUSE_COUNT: MouseType = 34;
pub type FacingType = c_char;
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
pub unsafe fn operator_inc_7(mut n: *mut FacingType) -> FacingType {
    (*n) = ((((*n) as i32) + (1)) as FacingType);
    return (*n);
}
pub unsafe fn operator_post_inc_8(mut n: *mut FacingType, mut _a1: i32) -> FacingType {
    let mut o: FacingType = (*n);
    (unsafe {
        let _n: *mut FacingType = n;
        operator_inc_7(_n)
    });
    return o;
}
pub type DirType = u8;
pub const DirType_DIR_MIN: DirType = 0;
pub const DirType_DIR_N: DirType = 0;
pub const DirType_DIR_NE: DirType = 32;
pub const DirType_DIR_E: DirType = 64;
pub const DirType_DIR_SE: DirType = 96;
pub const DirType_DIR_S: DirType = 128;
pub const DirType_DIR_SW: DirType = 160;
pub const DirType_DIR_W: DirType = 192;
pub const DirType_DIR_NW: DirType = 224;
pub const DirType_DIR_MAX: DirType = 255;
pub type WindowNumberType = u32;
pub const WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;
pub const WindowNumberType_WINDOW_ERROR: WindowNumberType = 1;
pub const WindowNumberType_WINDOW_TACTICAL: WindowNumberType = 2;
pub const WindowNumberType_WINDOW_MENU: WindowNumberType = 3;
pub const WindowNumberType_WINDOW_SIDEBAR: WindowNumberType = 4;
pub const WindowNumberType_WINDOW_EDITOR: WindowNumberType = 5;
pub const WindowNumberType_WINDOW_PARTIAL: WindowNumberType = 6;
pub const WindowNumberType_WINDOW_CUSTOM: WindowNumberType = 7;
pub const WindowNumberType_WINDOW_VIRTUAL: WindowNumberType = 8;
pub type WindowIndexType = u32;
pub const WindowIndexType_WINDOWX: WindowIndexType = 0;
pub const WindowIndexType_WINDOWY: WindowIndexType = 1;
pub const WindowIndexType_WINDOWWIDTH: WindowIndexType = 2;
pub const WindowIndexType_WINDOWHEIGHT: WindowIndexType = 3;
pub const WindowIndexType_WINDOWFCOL: WindowIndexType = 4;
pub const WindowIndexType_WINDOWBCOL: WindowIndexType = 5;
pub const WindowIndexType_WINDOWCURSORX: WindowIndexType = 6;
pub const WindowIndexType_WINDOWCURSORY: WindowIndexType = 7;
pub type BenchType = u32;
pub const BenchType_BENCH_GAME_FRAME: BenchType = 0;
pub const BenchType_BENCH_FINDPATH: BenchType = 1;
pub const BenchType_BENCH_GREATEST_THREAT: BenchType = 2;
pub const BenchType_BENCH_AI: BenchType = 3;
pub const BenchType_BENCH_CELL: BenchType = 4;
pub const BenchType_BENCH_SIDEBAR: BenchType = 5;
pub const BenchType_BENCH_RADAR: BenchType = 6;
pub const BenchType_BENCH_TACTICAL: BenchType = 7;
pub const BenchType_BENCH_PCP: BenchType = 8;
pub const BenchType_BENCH_EVAL_OBJECT: BenchType = 9;
pub const BenchType_BENCH_EVAL_CELL: BenchType = 10;
pub const BenchType_BENCH_EVAL_WALL: BenchType = 11;
pub const BenchType_BENCH_POWER: BenchType = 12;
pub const BenchType_BENCH_TABS: BenchType = 13;
pub const BenchType_BENCH_SHROUD: BenchType = 14;
pub const BenchType_BENCH_ANIMS: BenchType = 15;
pub const BenchType_BENCH_OBJECTS: BenchType = 16;
pub const BenchType_BENCH_PALETTE: BenchType = 17;
pub const BenchType_BENCH_GSCREEN_RENDER: BenchType = 18;
pub const BenchType_BENCH_BLIT_DISPLAY: BenchType = 19;
pub const BenchType_BENCH_MISSION: BenchType = 20;
pub const BenchType_BENCH_RULES: BenchType = 21;
pub const BenchType_BENCH_SCENARIO: BenchType = 22;
pub const BenchType_BENCH_COUNT: BenchType = 23;
pub const BenchType_BENCH_FIRST: BenchType = 0;
pub type VisualType = u32;
pub const VisualType_VISUAL_NORMAL: VisualType = 0;
pub const VisualType_VISUAL_INDISTINCT: VisualType = 1;
pub const VisualType_VISUAL_DARKEN: VisualType = 2;
pub const VisualType_VISUAL_SHADOWY: VisualType = 3;
pub const VisualType_VISUAL_RIPPLE: VisualType = 4;
pub const VisualType_VISUAL_HIDDEN: VisualType = 5;
pub type MarkType = u8;
pub const MarkType_MARK_UP: MarkType = 0;
pub const MarkType_MARK_DOWN: MarkType = 1;
pub const MarkType_MARK_CHANGE: MarkType = 2;
pub const MarkType_MARK_CHANGE_REDRAW: MarkType = 3;
pub const MarkType_MARK_OVERLAP_DOWN: MarkType = 4;
pub const MarkType_MARK_OVERLAP_UP: MarkType = 5;
pub type KeyNumType = u32;
pub const KeyNumType_KN_NONE: KeyNumType = 0;
pub const KeyNumType_KN_TAB: KeyNumType = 9;
pub const KeyNumType_KN_LSHIFT: KeyNumType = 16;
pub const KeyNumType_KN_BUTTON: KeyNumType = 32768;
pub type PlayerColorType = c_char;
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
pub type UnitType = c_char;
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
pub const UnitType_UNIT_CHRONOTANK: UnitType = 14;
pub const UnitType_UNIT_TESLATANK: UnitType = 15;
pub const UnitType_UNIT_MAD: UnitType = 16;
pub const UnitType_UNIT_DEMOTRUCK: UnitType = 17;
pub const UnitType_UNIT_COUNT: UnitType = 18;
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LEFTPRESS_9_SyncCell<T>(T);
impl<T> std::ops::Deref for LEFTPRESS_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LEFTPRESS_9_SyncCell<T> {}
unsafe impl<T> Send for LEFTPRESS_9_SyncCell<T> {}

unsafe fn __static_init_LEFTPRESS_9() -> LEFTPRESS_9_SyncCell<i32> {
    LEFTPRESS_9_SyncCell(unsafe {  1 
    })
}

/// The static, initialised exactly once.
pub static LEFTPRESS_9: std::sync::OnceLock<LEFTPRESS_9_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LEFTPRESS_9_get() -> &'static i32 {
    &LEFTPRESS_9.get_or_init(|| unsafe { __static_init_LEFTPRESS_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LEFTPRESS_9_get_mut() -> &'static mut i32 {
    let cell = LEFTPRESS_9.get_or_init(|| unsafe { __static_init_LEFTPRESS_9() });
    &mut (*(cell as *const LEFTPRESS_9_SyncCell<i32> as *mut LEFTPRESS_9_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LEFTHELD_10_SyncCell<T>(T);
impl<T> std::ops::Deref for LEFTHELD_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LEFTHELD_10_SyncCell<T> {}
unsafe impl<T> Send for LEFTHELD_10_SyncCell<T> {}

unsafe fn __static_init_LEFTHELD_10() -> LEFTHELD_10_SyncCell<i32> {
    LEFTHELD_10_SyncCell(unsafe {  2 
    })
}

/// The static, initialised exactly once.
pub static LEFTHELD_10: std::sync::OnceLock<LEFTHELD_10_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LEFTHELD_10_get() -> &'static i32 {
    &LEFTHELD_10.get_or_init(|| unsafe { __static_init_LEFTHELD_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LEFTHELD_10_get_mut() -> &'static mut i32 {
    let cell = LEFTHELD_10.get_or_init(|| unsafe { __static_init_LEFTHELD_10() });
    &mut (*(cell as *const LEFTHELD_10_SyncCell<i32> as *mut LEFTHELD_10_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LEFTRELEASE_11_SyncCell<T>(T);
impl<T> std::ops::Deref for LEFTRELEASE_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LEFTRELEASE_11_SyncCell<T> {}
unsafe impl<T> Send for LEFTRELEASE_11_SyncCell<T> {}

unsafe fn __static_init_LEFTRELEASE_11() -> LEFTRELEASE_11_SyncCell<i32> {
    LEFTRELEASE_11_SyncCell(unsafe {  4 
    })
}

/// The static, initialised exactly once.
pub static LEFTRELEASE_11: std::sync::OnceLock<LEFTRELEASE_11_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LEFTRELEASE_11_get() -> &'static i32 {
    &LEFTRELEASE_11.get_or_init(|| unsafe { __static_init_LEFTRELEASE_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LEFTRELEASE_11_get_mut() -> &'static mut i32 {
    let cell = LEFTRELEASE_11.get_or_init(|| unsafe { __static_init_LEFTRELEASE_11() });
    &mut (*(cell as *const LEFTRELEASE_11_SyncCell<i32> as *mut LEFTRELEASE_11_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LEFTUP_12_SyncCell<T>(T);
impl<T> std::ops::Deref for LEFTUP_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LEFTUP_12_SyncCell<T> {}
unsafe impl<T> Send for LEFTUP_12_SyncCell<T> {}

unsafe fn __static_init_LEFTUP_12() -> LEFTUP_12_SyncCell<i32> {
    LEFTUP_12_SyncCell(unsafe {  8 
    })
}

/// The static, initialised exactly once.
pub static LEFTUP_12: std::sync::OnceLock<LEFTUP_12_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LEFTUP_12_get() -> &'static i32 {
    &LEFTUP_12.get_or_init(|| unsafe { __static_init_LEFTUP_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LEFTUP_12_get_mut() -> &'static mut i32 {
    let cell = LEFTUP_12.get_or_init(|| unsafe { __static_init_LEFTUP_12() });
    &mut (*(cell as *const LEFTUP_12_SyncCell<i32> as *mut LEFTUP_12_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RIGHTPRESS_13_SyncCell<T>(T);
impl<T> std::ops::Deref for RIGHTPRESS_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RIGHTPRESS_13_SyncCell<T> {}
unsafe impl<T> Send for RIGHTPRESS_13_SyncCell<T> {}

unsafe fn __static_init_RIGHTPRESS_13() -> RIGHTPRESS_13_SyncCell<i32> {
    RIGHTPRESS_13_SyncCell(unsafe {  16 
    })
}

/// The static, initialised exactly once.
pub static RIGHTPRESS_13: std::sync::OnceLock<RIGHTPRESS_13_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RIGHTPRESS_13_get() -> &'static i32 {
    &RIGHTPRESS_13.get_or_init(|| unsafe { __static_init_RIGHTPRESS_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RIGHTPRESS_13_get_mut() -> &'static mut i32 {
    let cell = RIGHTPRESS_13.get_or_init(|| unsafe { __static_init_RIGHTPRESS_13() });
    &mut (*(cell as *const RIGHTPRESS_13_SyncCell<i32> as *mut RIGHTPRESS_13_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RIGHTHELD_14_SyncCell<T>(T);
impl<T> std::ops::Deref for RIGHTHELD_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RIGHTHELD_14_SyncCell<T> {}
unsafe impl<T> Send for RIGHTHELD_14_SyncCell<T> {}

unsafe fn __static_init_RIGHTHELD_14() -> RIGHTHELD_14_SyncCell<i32> {
    RIGHTHELD_14_SyncCell(unsafe {  32 
    })
}

/// The static, initialised exactly once.
pub static RIGHTHELD_14: std::sync::OnceLock<RIGHTHELD_14_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RIGHTHELD_14_get() -> &'static i32 {
    &RIGHTHELD_14.get_or_init(|| unsafe { __static_init_RIGHTHELD_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RIGHTHELD_14_get_mut() -> &'static mut i32 {
    let cell = RIGHTHELD_14.get_or_init(|| unsafe { __static_init_RIGHTHELD_14() });
    &mut (*(cell as *const RIGHTHELD_14_SyncCell<i32> as *mut RIGHTHELD_14_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RIGHTRELEASE_15_SyncCell<T>(T);
impl<T> std::ops::Deref for RIGHTRELEASE_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RIGHTRELEASE_15_SyncCell<T> {}
unsafe impl<T> Send for RIGHTRELEASE_15_SyncCell<T> {}

unsafe fn __static_init_RIGHTRELEASE_15() -> RIGHTRELEASE_15_SyncCell<i32> {
    RIGHTRELEASE_15_SyncCell(unsafe {  64 
    })
}

/// The static, initialised exactly once.
pub static RIGHTRELEASE_15: std::sync::OnceLock<RIGHTRELEASE_15_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RIGHTRELEASE_15_get() -> &'static i32 {
    &RIGHTRELEASE_15.get_or_init(|| unsafe { __static_init_RIGHTRELEASE_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RIGHTRELEASE_15_get_mut() -> &'static mut i32 {
    let cell = RIGHTRELEASE_15.get_or_init(|| unsafe { __static_init_RIGHTRELEASE_15() });
    &mut (*(cell as *const RIGHTRELEASE_15_SyncCell<i32> as *mut RIGHTRELEASE_15_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RIGHTUP_16_SyncCell<T>(T);
impl<T> std::ops::Deref for RIGHTUP_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RIGHTUP_16_SyncCell<T> {}
unsafe impl<T> Send for RIGHTUP_16_SyncCell<T> {}

unsafe fn __static_init_RIGHTUP_16() -> RIGHTUP_16_SyncCell<i32> {
    RIGHTUP_16_SyncCell(unsafe {  128 
    })
}

/// The static, initialised exactly once.
pub static RIGHTUP_16: std::sync::OnceLock<RIGHTUP_16_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RIGHTUP_16_get() -> &'static i32 {
    &RIGHTUP_16.get_or_init(|| unsafe { __static_init_RIGHTUP_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RIGHTUP_16_get_mut() -> &'static mut i32 {
    let cell = RIGHTUP_16.get_or_init(|| unsafe { __static_init_RIGHTUP_16() });
    &mut (*(cell as *const RIGHTUP_16_SyncCell<i32> as *mut RIGHTUP_16_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KEYBOARD_INPUT_17_SyncCell<T>(T);
impl<T> std::ops::Deref for KEYBOARD_INPUT_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KEYBOARD_INPUT_17_SyncCell<T> {}
unsafe impl<T> Send for KEYBOARD_INPUT_17_SyncCell<T> {}

unsafe fn __static_init_KEYBOARD_INPUT_17() -> KEYBOARD_INPUT_17_SyncCell<i32> {
    KEYBOARD_INPUT_17_SyncCell(unsafe {  256 
    })
}

/// The static, initialised exactly once.
pub static KEYBOARD_INPUT_17: std::sync::OnceLock<KEYBOARD_INPUT_17_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KEYBOARD_INPUT_17_get() -> &'static i32 {
    &KEYBOARD_INPUT_17.get_or_init(|| unsafe { __static_init_KEYBOARD_INPUT_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KEYBOARD_INPUT_17_get_mut() -> &'static mut i32 {
    let cell = KEYBOARD_INPUT_17.get_or_init(|| unsafe { __static_init_KEYBOARD_INPUT_17() });
    &mut (*(cell as *const KEYBOARD_INPUT_17_SyncCell<i32> as *mut KEYBOARD_INPUT_17_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SHAPE_NORMAL_18_SyncCell<T>(T);
impl<T> std::ops::Deref for SHAPE_NORMAL_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SHAPE_NORMAL_18_SyncCell<T> {}
unsafe impl<T> Send for SHAPE_NORMAL_18_SyncCell<T> {}

unsafe fn __static_init_SHAPE_NORMAL_18() -> SHAPE_NORMAL_18_SyncCell<i32> {
    SHAPE_NORMAL_18_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static SHAPE_NORMAL_18: std::sync::OnceLock<SHAPE_NORMAL_18_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_NORMAL_18_get() -> &'static i32 {
    &SHAPE_NORMAL_18.get_or_init(|| unsafe { __static_init_SHAPE_NORMAL_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_NORMAL_18_get_mut() -> &'static mut i32 {
    let cell = SHAPE_NORMAL_18.get_or_init(|| unsafe { __static_init_SHAPE_NORMAL_18() });
    &mut (*(cell as *const SHAPE_NORMAL_18_SyncCell<i32> as *mut SHAPE_NORMAL_18_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SHAPE_WIN_REL_19_SyncCell<T>(T);
impl<T> std::ops::Deref for SHAPE_WIN_REL_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SHAPE_WIN_REL_19_SyncCell<T> {}
unsafe impl<T> Send for SHAPE_WIN_REL_19_SyncCell<T> {}

unsafe fn __static_init_SHAPE_WIN_REL_19() -> SHAPE_WIN_REL_19_SyncCell<i32> {
    SHAPE_WIN_REL_19_SyncCell(unsafe {  16 
    })
}

/// The static, initialised exactly once.
pub static SHAPE_WIN_REL_19: std::sync::OnceLock<SHAPE_WIN_REL_19_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_WIN_REL_19_get() -> &'static i32 {
    &SHAPE_WIN_REL_19.get_or_init(|| unsafe { __static_init_SHAPE_WIN_REL_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_WIN_REL_19_get_mut() -> &'static mut i32 {
    let cell = SHAPE_WIN_REL_19.get_or_init(|| unsafe { __static_init_SHAPE_WIN_REL_19() });
    &mut (*(cell as *const SHAPE_WIN_REL_19_SyncCell<i32> as *mut SHAPE_WIN_REL_19_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SHAPE_CENTER_20_SyncCell<T>(T);
impl<T> std::ops::Deref for SHAPE_CENTER_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SHAPE_CENTER_20_SyncCell<T> {}
unsafe impl<T> Send for SHAPE_CENTER_20_SyncCell<T> {}

unsafe fn __static_init_SHAPE_CENTER_20() -> SHAPE_CENTER_20_SyncCell<i32> {
    SHAPE_CENTER_20_SyncCell(unsafe {  32 
    })
}

/// The static, initialised exactly once.
pub static SHAPE_CENTER_20: std::sync::OnceLock<SHAPE_CENTER_20_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_CENTER_20_get() -> &'static i32 {
    &SHAPE_CENTER_20.get_or_init(|| unsafe { __static_init_SHAPE_CENTER_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_CENTER_20_get_mut() -> &'static mut i32 {
    let cell = SHAPE_CENTER_20.get_or_init(|| unsafe { __static_init_SHAPE_CENTER_20() });
    &mut (*(cell as *const SHAPE_CENTER_20_SyncCell<i32> as *mut SHAPE_CENTER_20_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SHAPE_FADING_21_SyncCell<T>(T);
impl<T> std::ops::Deref for SHAPE_FADING_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SHAPE_FADING_21_SyncCell<T> {}
unsafe impl<T> Send for SHAPE_FADING_21_SyncCell<T> {}

unsafe fn __static_init_SHAPE_FADING_21() -> SHAPE_FADING_21_SyncCell<i32> {
    SHAPE_FADING_21_SyncCell(unsafe {  256 
    })
}

/// The static, initialised exactly once.
pub static SHAPE_FADING_21: std::sync::OnceLock<SHAPE_FADING_21_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_FADING_21_get() -> &'static i32 {
    &SHAPE_FADING_21.get_or_init(|| unsafe { __static_init_SHAPE_FADING_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_FADING_21_get_mut() -> &'static mut i32 {
    let cell = SHAPE_FADING_21.get_or_init(|| unsafe { __static_init_SHAPE_FADING_21() });
    &mut (*(cell as *const SHAPE_FADING_21_SyncCell<i32> as *mut SHAPE_FADING_21_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SHAPE_GHOST_22_SyncCell<T>(T);
impl<T> std::ops::Deref for SHAPE_GHOST_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SHAPE_GHOST_22_SyncCell<T> {}
unsafe impl<T> Send for SHAPE_GHOST_22_SyncCell<T> {}

unsafe fn __static_init_SHAPE_GHOST_22() -> SHAPE_GHOST_22_SyncCell<i32> {
    SHAPE_GHOST_22_SyncCell(unsafe {  4096 
    })
}

/// The static, initialised exactly once.
pub static SHAPE_GHOST_22: std::sync::OnceLock<SHAPE_GHOST_22_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_GHOST_22_get() -> &'static i32 {
    &SHAPE_GHOST_22.get_or_init(|| unsafe { __static_init_SHAPE_GHOST_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_GHOST_22_get_mut() -> &'static mut i32 {
    let cell = SHAPE_GHOST_22.get_or_init(|| unsafe { __static_init_SHAPE_GHOST_22() });
    &mut (*(cell as *const SHAPE_GHOST_22_SyncCell<i32> as *mut SHAPE_GHOST_22_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VOX_DEPLOY_23_SyncCell<T>(T);
impl<T> std::ops::Deref for VOX_DEPLOY_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VOX_DEPLOY_23_SyncCell<T> {}
unsafe impl<T> Send for VOX_DEPLOY_23_SyncCell<T> {}

unsafe fn __static_init_VOX_DEPLOY_23() -> VOX_DEPLOY_23_SyncCell<i32> {
    VOX_DEPLOY_23_SyncCell(unsafe {  6 
    })
}

/// The static, initialised exactly once.
pub static VOX_DEPLOY_23: std::sync::OnceLock<VOX_DEPLOY_23_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VOX_DEPLOY_23_get() -> &'static i32 {
    &VOX_DEPLOY_23.get_or_init(|| unsafe { __static_init_VOX_DEPLOY_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VOX_DEPLOY_23_get_mut() -> &'static mut i32 {
    let cell = VOX_DEPLOY_23.get_or_init(|| unsafe { __static_init_VOX_DEPLOY_23() });
    &mut (*(cell as *const VOX_DEPLOY_23_SyncCell<i32> as *mut VOX_DEPLOY_23_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WAYPT_HOME_24_SyncCell<T>(T);
impl<T> std::ops::Deref for WAYPT_HOME_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WAYPT_HOME_24_SyncCell<T> {}
unsafe impl<T> Send for WAYPT_HOME_24_SyncCell<T> {}

unsafe fn __static_init_WAYPT_HOME_24() -> WAYPT_HOME_24_SyncCell<i32> {
    WAYPT_HOME_24_SyncCell(unsafe {  26 
    })
}

/// The static, initialised exactly once.
pub static WAYPT_HOME_24: std::sync::OnceLock<WAYPT_HOME_24_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WAYPT_HOME_24_get() -> &'static i32 {
    &WAYPT_HOME_24.get_or_init(|| unsafe { __static_init_WAYPT_HOME_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WAYPT_HOME_24_get_mut() -> &'static mut i32 {
    let cell = WAYPT_HOME_24.get_or_init(|| unsafe { __static_init_WAYPT_HOME_24() });
    &mut (*(cell as *const WAYPT_HOME_24_SyncCell<i32> as *mut WAYPT_HOME_24_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WAYPT_REINF_25_SyncCell<T>(T);
impl<T> std::ops::Deref for WAYPT_REINF_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WAYPT_REINF_25_SyncCell<T> {}
unsafe impl<T> Send for WAYPT_REINF_25_SyncCell<T> {}

unsafe fn __static_init_WAYPT_REINF_25() -> WAYPT_REINF_25_SyncCell<i32> {
    WAYPT_REINF_25_SyncCell(unsafe {  27 
    })
}

/// The static, initialised exactly once.
pub static WAYPT_REINF_25: std::sync::OnceLock<WAYPT_REINF_25_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WAYPT_REINF_25_get() -> &'static i32 {
    &WAYPT_REINF_25.get_or_init(|| unsafe { __static_init_WAYPT_REINF_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WAYPT_REINF_25_get_mut() -> &'static mut i32 {
    let cell = WAYPT_REINF_25.get_or_init(|| unsafe { __static_init_WAYPT_REINF_25() });
    &mut (*(cell as *const WAYPT_REINF_25_SyncCell<i32> as *mut WAYPT_REINF_25_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WAYPT_SPECIAL_26_SyncCell<T>(T);
impl<T> std::ops::Deref for WAYPT_SPECIAL_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WAYPT_SPECIAL_26_SyncCell<T> {}
unsafe impl<T> Send for WAYPT_SPECIAL_26_SyncCell<T> {}

unsafe fn __static_init_WAYPT_SPECIAL_26() -> WAYPT_SPECIAL_26_SyncCell<i32> {
    WAYPT_SPECIAL_26_SyncCell(unsafe {  100 
    })
}

/// The static, initialised exactly once.
pub static WAYPT_SPECIAL_26: std::sync::OnceLock<WAYPT_SPECIAL_26_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WAYPT_SPECIAL_26_get() -> &'static i32 {
    &WAYPT_SPECIAL_26.get_or_init(|| unsafe { __static_init_WAYPT_SPECIAL_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WAYPT_SPECIAL_26_get_mut() -> &'static mut i32 {
    let cell = WAYPT_SPECIAL_26.get_or_init(|| unsafe { __static_init_WAYPT_SPECIAL_26() });
    &mut (*(cell as *const WAYPT_SPECIAL_26_SyncCell<i32> as *mut WAYPT_SPECIAL_26_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WAYPT_COUNT_27_SyncCell<T>(T);
impl<T> std::ops::Deref for WAYPT_COUNT_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WAYPT_COUNT_27_SyncCell<T> {}
unsafe impl<T> Send for WAYPT_COUNT_27_SyncCell<T> {}

unsafe fn __static_init_WAYPT_COUNT_27() -> WAYPT_COUNT_27_SyncCell<i32> {
    WAYPT_COUNT_27_SyncCell(unsafe {  28 
    })
}

/// The static, initialised exactly once.
pub static WAYPT_COUNT_27: std::sync::OnceLock<WAYPT_COUNT_27_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WAYPT_COUNT_27_get() -> &'static i32 {
    &WAYPT_COUNT_27.get_or_init(|| unsafe { __static_init_WAYPT_COUNT_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WAYPT_COUNT_27_get_mut() -> &'static mut i32 {
    let cell = WAYPT_COUNT_27.get_or_init(|| unsafe { __static_init_WAYPT_COUNT_27() });
    &mut (*(cell as *const WAYPT_COUNT_27_SyncCell<i32> as *mut WAYPT_COUNT_27_SyncCell<i32>)).0
}
pub unsafe fn Cell_X_28(mut cell: i16) -> i32 {
    return ((cell as i32) & (127));
}
pub unsafe fn Cell_Y_29(mut cell: i16) -> i32 {
    return (((cell as i32) >> (7)) & (127));
}
pub unsafe fn XY_Cell_30(mut x: i32, mut y: i32) -> i16 {
    return ((((x) & (127)) | (((y) & (127)) << (7))) as i16);
}
pub unsafe fn XY_Coord_31(mut x: u16, mut y: u16) -> u32 {
    return ((((y as u32) << (16)) | (x as u32)) as u32);
}
pub unsafe fn Coord_X_32(mut coord: u32) -> u16 {
    return (((coord) & (65535_u32)) as u16);
}
pub unsafe fn Coord_Y_33(mut coord: u32) -> u16 {
    return ((((coord) >> (16)) & (65535_u32)) as u16);
}
pub unsafe fn Coord_Cell_34(mut coord: u32) -> i16 {
    return (unsafe {
        let _x: i32 = ((((coord) >> (8)) & (255_u32)) as i32);
        let _y: i32 = ((((coord) >> (24)) & (255_u32)) as i32);
        XY_Cell_30(_x, _y)
    });
}
pub unsafe fn Cell_Coord_35(mut cell: i16) -> u32 {
    let mut xraw: u32 = ((((unsafe { Cell_X_28(cell) }) as u32) << (8)) | (((256) / (2)) as u32));
    let mut yraw: u32 = ((((unsafe { Cell_Y_29(cell) }) as u32) << (8)) | (((256) / (2)) as u32));
    return (((xraw) | ((yraw) << (16))) as u32);
}
pub unsafe fn Coord_Add_36(mut c1: u32, mut c2: u32) -> u32 {
    let mut xraw: u32 = ((((((unsafe { Coord_X_32(c1) }) as i16) as i32)
        + (((unsafe { Coord_X_32(c2) }) as i16) as i32)) as u16) as u32);
    let mut yraw: u32 = ((((((unsafe { Coord_Y_33(c1) }) as i16) as i32)
        + (((unsafe { Coord_Y_33(c2) }) as i16) as i32)) as u16) as u32);
    return (((xraw) | ((yraw) << (16))) as u32);
}
pub unsafe fn Coord_Whole_37(mut coord: u32) -> u32 {
    return (((coord) & (4278255360_u32)) as u32);
}
pub unsafe fn Coord_Fraction_38(mut coord: u32) -> u32 {
    return (((coord) & (16711935_u32)) as u32);
}
pub unsafe fn Coord_XCell_39(mut coord: u32) -> i32 {
    return ((((coord) >> (8)) & (255_u32)) as i32);
}
pub unsafe fn Coord_YCell_40(mut coord: u32) -> i32 {
    return ((((coord) >> (24)) & (255_u32)) as i32);
}
pub unsafe fn Coord_XLepton_41(mut coord: u32) -> i32 {
    return (((coord) & (255_u32)) as i32);
}
pub unsafe fn Coord_YLepton_42(mut coord: u32) -> i32 {
    return ((((coord) >> (16)) & (255_u32)) as i32);
}
pub unsafe fn Cell_To_Lepton_43(mut cell_distance: i32) -> u16 {
    return ((((cell_distance as u8) as u32) << (8)) as u16);
}
pub unsafe fn Lepton_To_Cell_44(mut lepton_distance: u16) -> i32 {
    let mut cell: i32 = ((((lepton_distance as u32) >> (8)) & (255_u32)) as i32);
    if (((lepton_distance as i32) & (255)) >= ((256) / (2))) {
        cell += 1;
    }
    return cell;
}
pub unsafe fn Lepton_To_Pixel_45(mut lepton: u16) -> i32 {
    return ((((((lepton as i16) as i32) * (24)) + ((256) / (2)))
        - (if ((lepton as i32) < (0)) {
            ((256) - (1))
        } else {
            0
        }))
        / (256));
}
pub unsafe fn Pixel_To_Lepton_46(mut pixel: i32) -> u16 {
    return ((((((pixel) * (256)) + ((24) / (2)))
        - (if ((pixel) < (0)) { ((24) - (1)) } else { 0 }))
        / (24)) as u16);
}
pub unsafe fn XYP_Coord_47(mut x: i32, mut y: i32) -> u32 {
    return (unsafe {
        let _x: u16 = (unsafe { Pixel_To_Lepton_46(x) });
        let _y: u16 = (unsafe { Pixel_To_Lepton_46(y) });
        XY_Coord_31(_x, _y)
    });
}
pub unsafe fn Dir_Facing_48(mut facing: DirType) -> FacingType {
    return (((((((facing as i32) + (16)) as u8) as i32) & (255)) >> (5)) as FacingType);
}
pub unsafe fn Facing_Dir_49(mut facing: FacingType) -> DirType {
    return (((facing as i32) << (5)) as DirType);
}
pub unsafe fn Adjacent_Cell_50(mut cell: i16, mut dir: FacingType) -> i16 {
    return (((cell as i32)
        + ((*AdjacentCell_51_get_mut())
            [((dir as i32) & (7)) as usize] as i32)) as i16);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AdjacentCell_51_SyncCell<T>(T);
impl<T> std::ops::Deref for AdjacentCell_51_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AdjacentCell_51_SyncCell<T> {}
unsafe impl<T> Send for AdjacentCell_51_SyncCell<T> {}

unsafe fn __static_init_AdjacentCell_51() -> AdjacentCell_51_SyncCell<[i16; 8]> {
    AdjacentCell_51_SyncCell(unsafe { 
    [
        (-128_i32 as i16),
        (((-128_i32) + (1)) as i16),
        1_i16,
        (((128) + (1)) as i16),
        128_i16,
        (((128) - (1)) as i16),
        (-1_i32 as i16),
        (((-128_i32) - (1)) as i16),
    ]

    })
}

/// The static, initialised exactly once.
pub static AdjacentCell_51: std::sync::OnceLock<AdjacentCell_51_SyncCell<[i16; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AdjacentCell_51_get() -> &'static [i16; 8] {
    &AdjacentCell_51.get_or_init(|| unsafe { __static_init_AdjacentCell_51() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AdjacentCell_51_get_mut() -> &'static mut [i16; 8] {
    let cell = AdjacentCell_51.get_or_init(|| unsafe { __static_init_AdjacentCell_51() });
    &mut (*(cell as *const AdjacentCell_51_SyncCell<[i16; 8]> as *mut AdjacentCell_51_SyncCell<[i16; 8]>)).0
}
pub unsafe fn Adjacent_Cell_52(mut cell: i16, mut dir: DirType) -> i16 {
    return (unsafe { Adjacent_Cell_50(cell, (unsafe { Dir_Facing_48(dir) })) });
}
pub unsafe fn Distance_53(mut coord1: u32, mut coord2: u32) -> i32 {
    let mut diff1: i32 =
        (((unsafe { Coord_Y_33(coord1) }) as i32) - ((unsafe { Coord_Y_33(coord2) }) as i32));
    if ((diff1) < (0)) {
        diff1 = -diff1;
    }
    let mut diff2: i32 =
        (((unsafe { Coord_X_32(coord1) }) as i32) - ((unsafe { Coord_X_32(coord2) }) as i32));
    if ((diff2) < (0)) {
        diff2 = -diff2;
    }
    if ((diff1) > (diff2)) {
        return (((diff1 as u32).wrapping_add(((diff2 as u32).wrapping_div(2_u32)))) as i32);
    }
    return (((diff2 as u32).wrapping_add(((diff1 as u32).wrapping_div(2_u32)))) as i32);
}
pub unsafe fn List_Copy_54(mut source: *const i16, mut len: i32, mut dest: *mut i16) {
    if (dest).is_null() {
        return;
    }
    'loop_: while ((len) > (0)) {
        (*dest) = (*source);
        if (((*dest) as i32) == (32767)) {
            break;
        }
        dest.postfix_inc();
        source.postfix_inc();
        len.postfix_dec();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TARGET_NONE_55_SyncCell<T>(T);
impl<T> std::ops::Deref for TARGET_NONE_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TARGET_NONE_55_SyncCell<T> {}
unsafe impl<T> Send for TARGET_NONE_55_SyncCell<T> {}

unsafe fn __static_init_TARGET_NONE_55() -> TARGET_NONE_55_SyncCell<i64> {
    TARGET_NONE_55_SyncCell(unsafe {  0_i64 
    })
}

/// The static, initialised exactly once.
pub static TARGET_NONE_55: std::sync::OnceLock<TARGET_NONE_55_SyncCell<i64>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TARGET_NONE_55_get() -> &'static i64 {
    &TARGET_NONE_55.get_or_init(|| unsafe { __static_init_TARGET_NONE_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TARGET_NONE_55_get_mut() -> &'static mut i64 {
    let cell = TARGET_NONE_55.get_or_init(|| unsafe { __static_init_TARGET_NONE_55() });
    &mut (*(cell as *const TARGET_NONE_55_SyncCell<i64> as *mut TARGET_NONE_55_SyncCell<i64>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NoInitClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Pipe {
    pub Buffer: [u8; 65536],
    pub Length: i32,
}
impl Default for Pipe {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Pipe = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Straw {
    pub Buffer: [u8; 65536],
    pub Length: i32,
    pub Pos: i32,
}
impl Default for Straw {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Straw = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BufferPipe {
    pub Buffer: [u8; 65536],
    pub Length: i32,
    pub Data: *mut c_void,
    pub Size: i32,
}
impl BufferPipe {
    pub unsafe fn construct(this: *mut Self, mut buffer: *mut c_void, mut size: i32) {
        (&raw mut (*this).Data).write(buffer);
        (&raw mut (*this).Size).write(size);
        (*this).Length = 0;
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BufferStraw {
    pub Buffer: [u8; 65536],
    pub Length: i32,
    pub Pos: i32,
    pub Data: *mut c_void,
    pub Size: i32,
}
impl BufferStraw {
    pub unsafe fn construct(this: *mut Self, mut buffer: *mut c_void, mut size: i32) {
        (&raw mut (*this).Data).write(buffer);
        (&raw mut (*this).Size).write(size);
        (*this).Length = size;
        (*this).Pos = 0;
        if (!(buffer).is_null()) && ((size) > (0)) {
            {
                let mut __tmp_1 = { ((*this).Buffer.as_mut_ptr() as *mut c_void) };
                let mut __tmp_2 = { (buffer).cast_const() };
                let mut __tmp_3 = {
                    (if ((size) < (::std::mem::size_of::<[u8; 65536]>() as i32)) {
                        size
                    } else {
                        (::std::mem::size_of::<[u8; 65536]>() as i32)
                    } as usize)
                };
                if __tmp_3 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_2, __tmp_1, __tmp_3)
                }
                __tmp_1
            };
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct VectorClass_CellClass_ {
    pub Data: *mut CellClass,
    pub Count_: i32,
    pub Capacity_: i32,
}
impl VectorClass_CellClass_ {
    pub unsafe fn Resize(this: *mut Self, mut count: i32) {
        if !((*this).Data).is_null() {
            free_unsafe(((*this).Data as *mut c_void));
        }
        (*this).Data = ((malloc_unsafe(
            (::std::mem::size_of::<CellClass>() as usize)
                .wrapping_mul(((if ((count) > (0)) { count } else { 1 }) as usize)),
        )) as *mut CellClass);
        (*this).Count_ = count;
        (*this).Capacity_ = count;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (count)) {
                'for_body: {
                    {
                        let __p: *mut CellClass = (*this).Data.offset(i as isize);
std::ptr::write(__p, std::mem::zeroed());
(*__p).Owner = HousesType_HOUSE_NONE;
(*__p).InfType = HousesType_HOUSE_NONE;
(*__p).Overlay = OverlayType_OVERLAY_NONE;
(*__p).Smudge = SmudgeType_SMUDGE_NONE;
(*__p).ClearToMoveResult = true;
(*__p).SpotFree = [true; 5];
                    };
                }
                i.postfix_inc();
            }
        }
    }
    pub unsafe fn operator_index_6(this: *mut Self, mut index: i32) -> *mut CellClass {
        // Bounds check: return static zeroed element on OOB to avoid UB.
        // Precondition: index in [0, Count_) for valid cell access.
        if index < 0 || index >= (*this).Count_ {
            static mut ZERO_CELL: CellClass = unsafe { std::mem::zeroed() };
            return &mut ZERO_CELL;
        }
        return &mut (*(*this).Data.offset((index) as isize));
    }
    pub unsafe fn operator_index_7(this: *const Self, mut index: i32) -> *const CellClass {
        // Bounds check: return static zeroed element on OOB to avoid UB.
        // Precondition: index in [0, Count_) for valid cell access.
        if index < 0 || index >= (*this).Count_ {
            static mut ZERO_CELL: CellClass = unsafe { std::mem::zeroed() };
            return &ZERO_CELL;
        }
        return &(*(*this).Data.offset((index) as isize));
    }
    pub unsafe fn ID_8(this: *const Self, mut ptr: *const CellClass) -> i32 {
        if !(!((*this).Data).is_null()) {
            return -1_i32;
        }
        return ((((ptr as usize - (*this).Data as usize) / ::std::mem::size_of::<CellClass>())
            as i64) as i32);
    }
    pub unsafe fn ID_9(this: *const Self, ref_: *const CellClass) -> i32 {
        return (unsafe { VectorClass_CellClass_::ID_8(this, (ref_)) });
    }
    pub unsafe fn Is_Allocated(this: *const Self) -> i32 {
        return ((!(((*this).Data).is_null())) as i32);
    }
}
impl Default for VectorClass_CellClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: VectorClass_CellClass_ = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_ObjectClass_ptr_ {
    pub Data: *mut *mut ObjectClass,
    pub ActiveCount: i32,
    pub Capacity_: i32,
    pub GrowthStep: i32,
}
impl DynamicVectorClass_ObjectClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Add(this: *mut Self, mut object: *const *mut ObjectClass) -> i32 {
        if (((*this).ActiveCount) >= ((*this).Capacity_)) {
            let mut nc: i32 = if (((*this).Capacity_) > (0)) {
                (((*this).Capacity_) * (2))
            } else {
                (*this).GrowthStep
            };
            if ((nc) < (1)) {
                nc = 1;
            }
            let mut nd: *mut *mut ObjectClass = ((malloc_unsafe(
                (::std::mem::size_of::<*mut ObjectClass>() as usize).wrapping_mul((nc as usize)),
            )) as *mut *mut ObjectClass);
            {
                let mut i: i32 = 0;
                'loop_: while ((i) < ((*this).ActiveCount)) {
                    'for_body: {
                        (*nd.offset((i) as isize)) = (*(*this).Data.offset((i) as isize));
                    }
                    i.postfix_inc();
                }
            }
            {
                let mut i: i32 = (*this).ActiveCount;
                'loop_: while ((i) < (nc)) {
                    'for_body: {
                        (Box::leak(Box::new(std::ptr::null_mut())) as *mut *mut ObjectClass);
                    }
                    i.postfix_inc();
                }
            }
            free_unsafe(((*this).Data as *mut c_void));
            (*this).Data = nd;
            (*this).Capacity_ = nc;
        }
        (*(*this).Data.offset(((*this).ActiveCount) as isize)) = (*object);
        return (*this).ActiveCount.postfix_inc();
    }
    pub unsafe fn Delete_8(this: *mut Self, mut object: *const *mut ObjectClass) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ActiveCount)) {
                'for_body: {
                    if ((*(*this).Data.offset((i) as isize)) == (*object)) {
                        {
                            let mut j: i32 = i;
                            'loop__2: while (((j) + (1)) < ((*this).ActiveCount)) {
                                'for_body_2: {
                                    (*(*this).Data.offset((j) as isize)) =
                                        (*(*this).Data.offset(((j) + (1)) as isize));
                                }
                                j.postfix_inc();
                            }
                        }
                        (*this).ActiveCount.postfix_dec();
                        return 1;
                    }
                }
                i.postfix_inc();
            }
        }
        return 0;
    }
    pub unsafe fn operator_index_13(this: *mut Self, mut index: i32) -> *mut *mut ObjectClass {
        return &mut (*(*this).Data.offset((index) as isize));
    }
}
impl Default for DynamicVectorClass_ObjectClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_ObjectClass_ptr_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_TriggerClass_ptr_ {
    Data: *mut *mut TriggerClass,
    ActiveCount: i32,
    Capacity_: i32,
    GrowthStep: i32,
}
impl Default for DynamicVectorClass_TriggerClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_TriggerClass_ptr_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorArrayClass_ObjectClass_ptr__10__0_ {
    Collection: [DynamicVectorClass_ObjectClass_ptr_; 10],
    Active: i32,
}
impl DynamicVectorArrayClass_ObjectClass_ptr__10__0_ {
pub unsafe fn Count_3(this: *const Self) -> i32 {
        return (unsafe {
            DynamicVectorClass_ObjectClass_ptr_::Count(
                &raw const (*this).Collection[((*this).Active) as usize],
            )
        });
    }
pub unsafe fn operator_index_5(this: *mut Self, mut index: u32) -> *mut *mut ObjectClass {
        return &mut (*(unsafe {
            DynamicVectorClass_ObjectClass_ptr_::operator_index_13(
                &raw mut (*this).Collection[((*this).Active) as usize],
                (index as i32),
            )
        }));
    }
pub unsafe fn Add_7(this: *mut Self, mut object: *const *mut ObjectClass) -> i32 {
        return (unsafe {
            DynamicVectorClass_ObjectClass_ptr_::Add(
                &raw mut (*this).Collection[((*this).Active) as usize],
                object,
            )
        });
    }
pub unsafe fn Delete_9(this: *mut Self, mut object: *const *mut ObjectClass) -> i32 {
        return (unsafe {
            DynamicVectorClass_ObjectClass_ptr_::Delete_8(
                &raw mut (*this).Collection[((*this).Active) as usize],
                object,
            )
        });
    }
pub unsafe fn Raw_15(this: *mut Self) -> *mut DynamicVectorClass_ObjectClass_ptr_ {
        return &mut (*this).Collection[((*this).Active) as usize];
    }
}
impl Default for DynamicVectorArrayClass_ObjectClass_ptr__10__0_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorArrayClass_ObjectClass_ptr__10__0_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BooleanVectorClass {
    Bits: *mut bool,
    BitCount: i32,
}
impl BooleanVectorClass {
    pub unsafe fn Resize(this: *mut Self, mut size: u32) -> i32 {
        free_unsafe(((*this).Bits as *mut c_void));
        (*this).Bits = ((malloc_unsafe(
            (::std::mem::size_of::<bool>() as usize)
                .wrapping_mul(((if ((size) > (0_u32)) { size } else { 1_u32 }) as usize)),
        )) as *mut bool);
        (*this).BitCount = (size as i32);
        {
            let mut i: u32 = 0_u32;
            'loop_: while ((i) < (size)) {
                'for_body: {
                    (*(*this).Bits.offset((i) as isize)) = false;
                }
                i.postfix_inc();
            }
        }
        return (*this).BitCount;
    }
    pub unsafe fn Length(this: *const Self) -> i32 {
        return (*this).BitCount;
    }
    pub unsafe fn Reset(this: *mut Self) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).BitCount)) {
                'for_body: {
                    (*(*this).Bits.offset((i) as isize)) = false;
                }
                i.postfix_inc();
            }
        }
    }
    pub unsafe fn Set(this: *mut Self) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).BitCount)) {
                'for_body: {
                    (*(*this).Bits.offset((i) as isize)) = true;
                }
                i.postfix_inc();
            }
        }
    }
    pub unsafe fn Clear(this: *mut Self) {
        free_unsafe(((*this).Bits as *mut c_void));
        (*this).Bits = std::ptr::null_mut();
        (*this).BitCount = 0;
    }
    pub unsafe fn Is_True(this: *const Self, mut index: i32) -> bool {
        if (((index) < (0)) || ((index) >= ((*this).BitCount))) || (!(!((*this).Bits).is_null())) {
            return false;
        }
        return (*(*this).Bits.offset((index) as isize));
    }
    pub unsafe fn operator_index_8(this: *mut Self, mut index: i32) -> *mut bool {
        return &mut (*(*this).Bits.offset((index) as isize));
    }
    pub unsafe fn operator_index_9(this: *const Self, mut index: i32) -> *const bool {
        return &(*(*this).Bits.offset((index) as isize));
    }
}
impl Default for BooleanVectorClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BooleanVectorClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectTypeClass {
    pub IsSelectable: bool,
    pub IsFootprint: bool,
    pub TypeRtti: RTTIType,
}
impl ObjectTypeClass {
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return (*this).TypeRtti;
    }
    pub unsafe fn Coord_Fixup(this: *const Self, mut coord: u32) -> u32 {
        return coord;
    }
}
impl Default for ObjectTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TechnoTypeClass {
    pub IsSelectable: bool,
    pub IsFootprint: bool,
    pub TypeRtti: RTTIType,
    pub MaxSpeed: MPHType,
    pub Speed: SpeedType,
    pub SightRange: i32,
    pub Adjacent: i32,
    pub IsWall: bool,
    pub IsBase: bool,
    pub WidthValue: i32,
    pub HeightValue: i32,
    pub IsToHarvest: bool,
}
impl TechnoTypeClass {
    pub unsafe fn Width(this: *const Self) -> i32 {
        return (*this).WidthValue;
    }
    pub unsafe fn Height(this: *const Self) -> i32 {
        return (*this).HeightValue;
    }
}
impl Default for TechnoTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BuildingTypeClass {
    pub IsSelectable: bool,
    pub IsFootprint: bool,
    pub TypeRtti: RTTIType,
    pub MaxSpeed: MPHType,
    pub Speed: SpeedType,
    pub SightRange: i32,
    pub Adjacent: i32,
    pub IsWall: bool,
    pub IsBase: bool,
    pub WidthValue: i32,
    pub HeightValue: i32,
    pub IsToHarvest: bool,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct UnitTypeClass {
    pub IsSelectable: bool,
    pub IsFootprint: bool,
    pub TypeRtti: RTTIType,
    pub MaxSpeed: MPHType,
    pub Speed: SpeedType,
    pub SightRange: i32,
    pub Adjacent: i32,
    pub IsWall: bool,
    pub IsBase: bool,
    pub WidthValue: i32,
    pub HeightValue: i32,
    pub IsToHarvest: bool,
}
impl Default for UnitTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct InfantryTypeClass {
    pub IsSelectable: bool,
    pub IsFootprint: bool,
    pub TypeRtti: RTTIType,
    pub MaxSpeed: MPHType,
    pub Speed: SpeedType,
    pub SightRange: i32,
    pub Adjacent: i32,
    pub IsWall: bool,
    pub IsBase: bool,
    pub WidthValue: i32,
    pub HeightValue: i32,
    pub IsToHarvest: bool,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AircraftTypeClass {
    pub IsSelectable: bool,
    pub IsFootprint: bool,
    pub TypeRtti: RTTIType,
    pub MaxSpeed: MPHType,
    pub Speed: SpeedType,
    pub SightRange: i32,
    pub Adjacent: i32,
    pub IsWall: bool,
    pub IsBase: bool,
    pub WidthValue: i32,
    pub HeightValue: i32,
    pub IsToHarvest: bool,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct VesselTypeClass {
    pub IsSelectable: bool,
    pub IsFootprint: bool,
    pub TypeRtti: RTTIType,
    pub MaxSpeed: MPHType,
    pub Speed: SpeedType,
    pub SightRange: i32,
    pub Adjacent: i32,
    pub IsWall: bool,
    pub IsBase: bool,
    pub WidthValue: i32,
    pub HeightValue: i32,
    pub IsToHarvest: bool,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TerrainTypeClass {
    pub IsSelectable: bool,
    pub IsFootprint: bool,
    pub TypeRtti: RTTIType,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BulletTypeClass {
    pub IsSelectable: bool,
    pub IsFootprint: bool,
    pub TypeRtti: RTTIType,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AnimTypeClass {
    pub IsSelectable: bool,
    pub IsFootprint: bool,
    pub TypeRtti: RTTIType,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TemplateTypeClass {
    pub Width: i32,
    pub Height: i32,
    pub IsCrate: bool,
}
impl Default for TemplateTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TemplateTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct OverlayTypeClass {
    pub IsCrate: bool,
    pub IsWall: bool,
}
impl Default for OverlayTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OverlayTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SmudgeTypeClass {
    pub IsBib: bool,
}
impl Default for SmudgeTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SmudgeTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TriggerTypeClass {
    pub Id: i32,
}
impl Default for TriggerTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseTypeClass {
    pub House: HousesType,
}
impl HouseTypeClass {
    pub unsafe fn construct_1(this: *mut Self, mut house: HousesType) {
        (&raw mut (*this).House).write(house);
    }
}
impl Default for HouseTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseClass {
    pub Class: *mut HouseTypeClass,
    pub IsPlayerControl: bool,
    pub IsActive: bool,
    pub IsDefeated: bool,
    pub IsHuman: bool,
    pub Id: i32,
    pub RadarSpied: u32,
    pub AllyMask: u32,
    pub BScan: bool,
    pub IsGPSActive: bool,
    pub UnitToTeleport: i64,
}
impl Default for HouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectClass {
    pub Coord: u32,
    pub IsActive: bool,
    pub IsInLimbo: bool,
    pub Strength: i32,
    pub Height: i32,
    pub Id: i32,
    pub RttiKind: RTTIType,
    pub Layer: LayerType,
    pub TechnoFlag: bool,
    pub FootFlag: bool,
    pub SelectedByPlayer: bool,
    pub OwnedByPlayer: bool,
    pub PlayersArmy: bool,
    pub CanRepairFlag: bool,
    pub CanDemolishFlag: bool,
    pub SelectResult: bool,
    pub SelectCount: i32,
    pub UnselectCount: i32,
    pub LookCount: i32,
    pub MarkCount: i32,
    pub LastMark: i32,
    pub RenderCount: i32,
    pub ClickCount: i32,
    pub LastClickAction: i32,
    pub CenterCoordValue: u32,
    pub OwnerValue: HousesType,
    pub TargetValue: i64,
    pub ActionVsObject: ActionType,
    pub ActionVsCell: ActionType,
    pub TypePtr: *const ObjectTypeClass,
    pub OccupyListArr: [i16; 32],
    pub OverlapListArr: [i16; 32],
}
impl ObjectClass {
pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return (*this).RttiKind;
    }
pub unsafe fn Is_Techno(this: *const Self) -> bool {
        return (*this).TechnoFlag;
    }
pub unsafe fn Is_Foot(this: *const Self) -> bool {
        return (*this).FootFlag;
    }
pub unsafe fn Center_Coord(this: *const Self) -> u32 {
        return (*this).CenterCoordValue;
    }
pub unsafe fn Owner(this: *const Self) -> HousesType {
        return (*this).OwnerValue;
    }
pub unsafe fn Occupy_List(this: *const Self) -> *const i16 {
        return (*this).OccupyListArr.as_ptr();
    }
pub unsafe fn Overlap_List(this: *const Self) -> *const i16 {
        return (*this).OverlapListArr.as_ptr();
    }
pub unsafe fn In_Which_Layer(this: *const Self) -> LayerType {
        return (*this).Layer;
    }
pub unsafe fn As_Target(this: *const Self) -> i64 {
        return (*this).TargetValue;
    }
pub unsafe fn Is_Selected_By_Player(this: *const Self) -> bool {
        return (*this).SelectedByPlayer;
    }
pub unsafe fn Is_Owned_By_Player(this: *const Self) -> bool {
        return (*this).OwnedByPlayer;
    }
pub unsafe fn Is_Players_Army(this: *const Self) -> bool {
        return (*this).PlayersArmy;
    }
pub unsafe fn Can_Repair(this: *const Self) -> bool {
        return (*this).CanRepairFlag;
    }
pub unsafe fn Can_Demolish(this: *const Self) -> bool {
        return (*this).CanDemolishFlag;
    }
pub unsafe fn Full_Name(this: *const Self) -> i32 {
        return 0;
    }
pub unsafe fn Class_Of(this: *const Self) -> *const ObjectTypeClass {
        return if !((*this).TypePtr).is_null() {
            (&(*(*this).TypePtr) as *const ObjectTypeClass)
        } else {
            (&raw const (*DummyType_198_get_mut())
                as *const ObjectTypeClass)
        };
    }
pub unsafe fn Select(this: *mut Self, mut allowvoice: bool) -> bool {
        (*this).SelectCount.postfix_inc();
        if !((*this).SelectResult) {
            return false;
        }
        if (*this).SelectedByPlayer {
            return false;
        }
        (*this).SelectedByPlayer = true;
        (unsafe {
            let mut _object: *mut ObjectClass = this;
            DynamicVectorArrayClass_ObjectClass_ptr__10__0_::Add_7(
                &raw mut (*CurrentObject_64_get_mut()),
                &mut _object,
            )
        });
        return true;
    }
pub unsafe fn Unselect(this: *mut Self) {
        (*this).UnselectCount.postfix_inc();
        (*this).SelectedByPlayer = false;
        (unsafe {
            let mut _object: *mut ObjectClass = this;
            DynamicVectorArrayClass_ObjectClass_ptr__10__0_::Delete_9(
                &raw mut (*CurrentObject_64_get_mut()),
                &mut _object,
            )
        });
    }
pub unsafe fn Look(this: *mut Self) {
        (*this).LookCount.postfix_inc();
    }
pub unsafe fn Mark(this: *mut Self, mut mark: MarkType) -> bool {
        (*this).MarkCount.postfix_inc();
        (*this).LastMark = (mark as i32);
        return true;
    }
pub unsafe fn Render(this: *mut Self, mut forced: bool) {
        (*this).RenderCount.postfix_inc();
    }
pub unsafe fn Active_Click_With_22(
        this: *mut Self,
        mut action: ActionType,
        mut object: *const ObjectClass,
    ) {
        (*this).ClickCount.postfix_inc();
        (*this).LastClickAction = (action as i32);
    }
pub unsafe fn Active_Click_With_23(this: *mut Self, mut action: ActionType, mut cell: i16) {
        (*this).ClickCount.postfix_inc();
        (*this).LastClickAction = (action as i32);
    }
pub unsafe fn What_Action_24(this: *const Self, mut object: *const ObjectClass) -> ActionType {
        return (*this).ActionVsObject;
    }
pub unsafe fn What_Action_25(this: *const Self, mut cell: i16) -> ActionType {
        return (*this).ActionVsCell;
    }
}
impl Default for ObjectClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TechnoClass {
    pub Coord: u32,
    pub IsActive: bool,
    pub IsInLimbo: bool,
    pub Strength: i32,
    pub Height: i32,
    pub Id: i32,
    pub RttiKind: RTTIType,
    pub Layer: LayerType,
    pub TechnoFlag: bool,
    pub FootFlag: bool,
    pub SelectedByPlayer: bool,
    pub OwnedByPlayer: bool,
    pub PlayersArmy: bool,
    pub CanRepairFlag: bool,
    pub CanDemolishFlag: bool,
    pub SelectResult: bool,
    pub SelectCount: i32,
    pub UnselectCount: i32,
    pub LookCount: i32,
    pub MarkCount: i32,
    pub LastMark: i32,
    pub RenderCount: i32,
    pub ClickCount: i32,
    pub LastClickAction: i32,
    pub CenterCoordValue: u32,
    pub OwnerValue: HousesType,
    pub TargetValue: i64,
    pub ActionVsObject: ActionType,
    pub ActionVsCell: ActionType,
    pub TypePtr: *const ObjectTypeClass,
    pub OccupyListArr: [i16; 32],
    pub OverlapListArr: [i16; 32],
    pub House: *mut HouseClass,
    pub Class: *const TechnoTypeClass,
    pub CloakedFlag: bool,
    pub CloakedFlag2: bool,
    pub DiscoveredFlag: bool,
    pub IsDiscoveredByPlayer: bool,
    pub CanTeleportFlag: bool,
    pub InRangeFlag: bool,
    pub RevealedCount: i32,
}
impl TechnoClass {
pub unsafe fn Techno_Type_Class(this: *const Self) -> *const TechnoTypeClass {
        return (*this).Class;
    }
pub unsafe fn Visual_Character(this: *const Self) -> VisualType {
        return VisualType_VISUAL_NORMAL;
    }
pub unsafe fn Is_Cloaked_2(this: *const Self, mut house: *mut HouseClass) -> bool {
        return ((*this).CloakedFlag) || ((*this).CloakedFlag2);
    }
pub unsafe fn Is_Cloaked_3(
        this: *const Self,
        mut house: *mut HouseClass,
        mut always: bool,
    ) -> bool {
        return ((*this).CloakedFlag) || ((*this).CloakedFlag2);
    }
pub unsafe fn Is_Discovered_By_Player(this: *const Self, mut house: *mut HouseClass) -> bool {
        return (*this).DiscoveredFlag;
    }
pub unsafe fn Revealed(this: *mut Self, mut house: *mut HouseClass) {
        (*this).RevealedCount.postfix_inc();
    }
pub unsafe fn Can_Teleport_Here(this: *const Self, mut cell: i16) -> bool {
        return (*this).CanTeleportFlag;
    }
pub unsafe fn In_Range(this: *const Self, mut target: i64, mut distance: i32) -> bool {
        return (*this).InRangeFlag;
    }
}
impl Default for TechnoClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FootClass {
    pub Coord: u32,
    pub IsActive: bool,
    pub IsInLimbo: bool,
    pub Strength: i32,
    pub Height: i32,
    pub Id: i32,
    pub RttiKind: RTTIType,
    pub Layer: LayerType,
    pub TechnoFlag: bool,
    pub FootFlag: bool,
    pub SelectedByPlayer: bool,
    pub OwnedByPlayer: bool,
    pub PlayersArmy: bool,
    pub CanRepairFlag: bool,
    pub CanDemolishFlag: bool,
    pub SelectResult: bool,
    pub SelectCount: i32,
    pub UnselectCount: i32,
    pub LookCount: i32,
    pub MarkCount: i32,
    pub LastMark: i32,
    pub RenderCount: i32,
    pub ClickCount: i32,
    pub LastClickAction: i32,
    pub CenterCoordValue: u32,
    pub OwnerValue: HousesType,
    pub TargetValue: i64,
    pub ActionVsObject: ActionType,
    pub ActionVsCell: ActionType,
    pub TypePtr: *const ObjectTypeClass,
    pub OccupyListArr: [i16; 32],
    pub OverlapListArr: [i16; 32],
    pub House: *mut HouseClass,
    pub Class: *const TechnoTypeClass,
    pub CloakedFlag: bool,
    pub CloakedFlag2: bool,
    pub DiscoveredFlag: bool,
    pub IsDiscoveredByPlayer: bool,
    pub CanTeleportFlag: bool,
    pub InRangeFlag: bool,
    pub RevealedCount: i32,
    pub Group: i32,
    pub XFormOffset: i32,
    pub IsFormationMove: bool,
    pub AdjustDestValue: i16,
    pub HasAdjustDest: bool,
}
impl FootClass {
    pub unsafe fn Adjust_Dest(this: *const Self, mut cell: i16) -> i16 {
        return if (*this).HasAdjustDest {
            (*this).AdjustDestValue
        } else {
            cell
        };
    }
}
impl Default for FootClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FootClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct UnitClass {
    pub Coord: u32,
    pub IsActive: bool,
    pub IsInLimbo: bool,
    pub Strength: i32,
    pub Height: i32,
    pub Id: i32,
    pub RttiKind: RTTIType,
    pub Layer: LayerType,
    pub TechnoFlag: bool,
    pub FootFlag: bool,
    pub SelectedByPlayer: bool,
    pub OwnedByPlayer: bool,
    pub PlayersArmy: bool,
    pub CanRepairFlag: bool,
    pub CanDemolishFlag: bool,
    pub SelectResult: bool,
    pub SelectCount: i32,
    pub UnselectCount: i32,
    pub LookCount: i32,
    pub MarkCount: i32,
    pub LastMark: i32,
    pub RenderCount: i32,
    pub ClickCount: i32,
    pub LastClickAction: i32,
    pub CenterCoordValue: u32,
    pub OwnerValue: HousesType,
    pub TargetValue: i64,
    pub ActionVsObject: ActionType,
    pub ActionVsCell: ActionType,
    pub TypePtr: *const ObjectTypeClass,
    pub OccupyListArr: [i16; 32],
    pub OverlapListArr: [i16; 32],
    pub House: *mut HouseClass,
    pub Class: *const TechnoTypeClass,
    pub CloakedFlag: bool,
    pub CloakedFlag2: bool,
    pub DiscoveredFlag: bool,
    pub IsDiscoveredByPlayer: bool,
    pub CanTeleportFlag: bool,
    pub InRangeFlag: bool,
    pub RevealedCount: i32,
    pub Group: i32,
    pub XFormOffset: i32,
    pub IsFormationMove: bool,
    pub AdjustDestValue: i16,
    pub HasAdjustDest: bool,
    pub TypeId: i32,
    pub IsToHarvestFlag: bool,
}
impl UnitClass {
    pub unsafe fn operator_eq(this: *const Self, mut type_: UnitType) -> bool {
        return (((*this).TypeId) == (type_ as i32));
    }
    pub unsafe fn operator_ne(this: *const Self, mut type_: UnitType) -> bool {
        return (((*this).TypeId) != (type_ as i32));
    }
}
impl Default for UnitClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct InfantryClass {
    pub Coord: u32,
    pub IsActive: bool,
    pub IsInLimbo: bool,
    pub Strength: i32,
    pub Height: i32,
    pub Id: i32,
    pub RttiKind: RTTIType,
    pub Layer: LayerType,
    pub TechnoFlag: bool,
    pub FootFlag: bool,
    pub SelectedByPlayer: bool,
    pub OwnedByPlayer: bool,
    pub PlayersArmy: bool,
    pub CanRepairFlag: bool,
    pub CanDemolishFlag: bool,
    pub SelectResult: bool,
    pub SelectCount: i32,
    pub UnselectCount: i32,
    pub LookCount: i32,
    pub MarkCount: i32,
    pub LastMark: i32,
    pub RenderCount: i32,
    pub ClickCount: i32,
    pub LastClickAction: i32,
    pub CenterCoordValue: u32,
    pub OwnerValue: HousesType,
    pub TargetValue: i64,
    pub ActionVsObject: ActionType,
    pub ActionVsCell: ActionType,
    pub TypePtr: *const ObjectTypeClass,
    pub OccupyListArr: [i16; 32],
    pub OverlapListArr: [i16; 32],
    pub House: *mut HouseClass,
    pub Class: *const TechnoTypeClass,
    pub CloakedFlag: bool,
    pub CloakedFlag2: bool,
    pub DiscoveredFlag: bool,
    pub IsDiscoveredByPlayer: bool,
    pub CanTeleportFlag: bool,
    pub InRangeFlag: bool,
    pub RevealedCount: i32,
    pub Group: i32,
    pub XFormOffset: i32,
    pub IsFormationMove: bool,
    pub AdjustDestValue: i16,
    pub HasAdjustDest: bool,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BuildingClass {
    pub Coord: u32,
    pub IsActive: bool,
    pub IsInLimbo: bool,
    pub Strength: i32,
    pub Height: i32,
    pub Id: i32,
    pub RttiKind: RTTIType,
    pub Layer: LayerType,
    pub TechnoFlag: bool,
    pub FootFlag: bool,
    pub SelectedByPlayer: bool,
    pub OwnedByPlayer: bool,
    pub PlayersArmy: bool,
    pub CanRepairFlag: bool,
    pub CanDemolishFlag: bool,
    pub SelectResult: bool,
    pub SelectCount: i32,
    pub UnselectCount: i32,
    pub LookCount: i32,
    pub MarkCount: i32,
    pub LastMark: i32,
    pub RenderCount: i32,
    pub ClickCount: i32,
    pub LastClickAction: i32,
    pub CenterCoordValue: u32,
    pub OwnerValue: HousesType,
    pub TargetValue: i64,
    pub ActionVsObject: ActionType,
    pub ActionVsCell: ActionType,
    pub TypePtr: *const ObjectTypeClass,
    pub OccupyListArr: [i16; 32],
    pub OverlapListArr: [i16; 32],
    pub House: *mut HouseClass,
    pub Class: *const TechnoTypeClass,
    pub CloakedFlag: bool,
    pub CloakedFlag2: bool,
    pub DiscoveredFlag: bool,
    pub IsDiscoveredByPlayer: bool,
    pub CanTeleportFlag: bool,
    pub InRangeFlag: bool,
    pub RevealedCount: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AircraftClass {
    pub Coord: u32,
    pub IsActive: bool,
    pub IsInLimbo: bool,
    pub Strength: i32,
    pub Height: i32,
    pub Id: i32,
    pub RttiKind: RTTIType,
    pub Layer: LayerType,
    pub TechnoFlag: bool,
    pub FootFlag: bool,
    pub SelectedByPlayer: bool,
    pub OwnedByPlayer: bool,
    pub PlayersArmy: bool,
    pub CanRepairFlag: bool,
    pub CanDemolishFlag: bool,
    pub SelectResult: bool,
    pub SelectCount: i32,
    pub UnselectCount: i32,
    pub LookCount: i32,
    pub MarkCount: i32,
    pub LastMark: i32,
    pub RenderCount: i32,
    pub ClickCount: i32,
    pub LastClickAction: i32,
    pub CenterCoordValue: u32,
    pub OwnerValue: HousesType,
    pub TargetValue: i64,
    pub ActionVsObject: ActionType,
    pub ActionVsCell: ActionType,
    pub TypePtr: *const ObjectTypeClass,
    pub OccupyListArr: [i16; 32],
    pub OverlapListArr: [i16; 32],
    pub House: *mut HouseClass,
    pub Class: *const TechnoTypeClass,
    pub CloakedFlag: bool,
    pub CloakedFlag2: bool,
    pub DiscoveredFlag: bool,
    pub IsDiscoveredByPlayer: bool,
    pub CanTeleportFlag: bool,
    pub InRangeFlag: bool,
    pub RevealedCount: i32,
    pub Group: i32,
    pub XFormOffset: i32,
    pub IsFormationMove: bool,
    pub AdjustDestValue: i16,
    pub HasAdjustDest: bool,
    pub Altitude: i32,
}
impl Default for AircraftClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AircraftClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct VesselClass {
    pub Coord: u32,
    pub IsActive: bool,
    pub IsInLimbo: bool,
    pub Strength: i32,
    pub Height: i32,
    pub Id: i32,
    pub RttiKind: RTTIType,
    pub Layer: LayerType,
    pub TechnoFlag: bool,
    pub FootFlag: bool,
    pub SelectedByPlayer: bool,
    pub OwnedByPlayer: bool,
    pub PlayersArmy: bool,
    pub CanRepairFlag: bool,
    pub CanDemolishFlag: bool,
    pub SelectResult: bool,
    pub SelectCount: i32,
    pub UnselectCount: i32,
    pub LookCount: i32,
    pub MarkCount: i32,
    pub LastMark: i32,
    pub RenderCount: i32,
    pub ClickCount: i32,
    pub LastClickAction: i32,
    pub CenterCoordValue: u32,
    pub OwnerValue: HousesType,
    pub TargetValue: i64,
    pub ActionVsObject: ActionType,
    pub ActionVsCell: ActionType,
    pub TypePtr: *const ObjectTypeClass,
    pub OccupyListArr: [i16; 32],
    pub OverlapListArr: [i16; 32],
    pub House: *mut HouseClass,
    pub Class: *const TechnoTypeClass,
    pub CloakedFlag: bool,
    pub CloakedFlag2: bool,
    pub DiscoveredFlag: bool,
    pub IsDiscoveredByPlayer: bool,
    pub CanTeleportFlag: bool,
    pub InRangeFlag: bool,
    pub RevealedCount: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TerrainClass {
    pub Coord: u32,
    pub IsActive: bool,
    pub IsInLimbo: bool,
    pub Strength: i32,
    pub Height: i32,
    pub Id: i32,
    pub RttiKind: RTTIType,
    pub Layer: LayerType,
    pub TechnoFlag: bool,
    pub FootFlag: bool,
    pub SelectedByPlayer: bool,
    pub OwnedByPlayer: bool,
    pub PlayersArmy: bool,
    pub CanRepairFlag: bool,
    pub CanDemolishFlag: bool,
    pub SelectResult: bool,
    pub SelectCount: i32,
    pub UnselectCount: i32,
    pub LookCount: i32,
    pub MarkCount: i32,
    pub LastMark: i32,
    pub RenderCount: i32,
    pub ClickCount: i32,
    pub LastClickAction: i32,
    pub CenterCoordValue: u32,
    pub OwnerValue: HousesType,
    pub TargetValue: i64,
    pub ActionVsObject: ActionType,
    pub ActionVsCell: ActionType,
    pub TypePtr: *const ObjectTypeClass,
    pub OccupyListArr: [i16; 32],
    pub OverlapListArr: [i16; 32],
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AnimClass {
    pub Coord: u32,
    pub IsActive: bool,
    pub IsInLimbo: bool,
    pub Strength: i32,
    pub Height: i32,
    pub Id: i32,
    pub RttiKind: RTTIType,
    pub Layer: LayerType,
    pub TechnoFlag: bool,
    pub FootFlag: bool,
    pub SelectedByPlayer: bool,
    pub OwnedByPlayer: bool,
    pub PlayersArmy: bool,
    pub CanRepairFlag: bool,
    pub CanDemolishFlag: bool,
    pub SelectResult: bool,
    pub SelectCount: i32,
    pub UnselectCount: i32,
    pub LookCount: i32,
    pub MarkCount: i32,
    pub LastMark: i32,
    pub RenderCount: i32,
    pub ClickCount: i32,
    pub LastClickAction: i32,
    pub CenterCoordValue: u32,
    pub OwnerValue: HousesType,
    pub TargetValue: i64,
    pub ActionVsObject: ActionType,
    pub ActionVsCell: ActionType,
    pub TypePtr: *const ObjectTypeClass,
    pub OccupyListArr: [i16; 32],
    pub OverlapListArr: [i16; 32],
}
impl AnimClass {
    pub unsafe fn construct_1(this: *mut Self, mut type_: i32, mut coord: u32) {
        (*this).Coord = coord;
    }
}
impl Default for AnimClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AnimClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TypedPtrList_InfantryClass_ {
    pub Items: [*mut InfantryClass; 64],
    pub ActiveCount: i32,
}
impl Default for TypedPtrList_InfantryClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TypedPtrList_InfantryClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TypedPtrList_UnitClass_ {
    pub Items: [*mut UnitClass; 64],
    pub ActiveCount: i32,
}
impl Default for TypedPtrList_UnitClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TypedPtrList_UnitClass_ = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TypedPtrList_BuildingClass_ {
    pub Items: [*mut BuildingClass; 64],
    pub ActiveCount: i32,
}
impl Default for TypedPtrList_BuildingClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TypedPtrList_BuildingClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TypedPtrList_VesselClass_ {
    pub Items: [*mut VesselClass; 64],
    pub ActiveCount: i32,
}
impl Default for TypedPtrList_VesselClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TypedPtrList_VesselClass_ = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TypedPtrList_AircraftClass_ {
    pub Items: [*mut AircraftClass; 64],
    pub ActiveCount: i32,
}
impl Default for TypedPtrList_AircraftClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TypedPtrList_AircraftClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct LayerClass {
    pub Items: [*mut ObjectClass; 64],
    pub ActiveCount: i32,
    pub OneTimeCount: i32,
    pub InitCount: i32,
    pub SubmitCount: i32,
    pub SortedAddCount: i32,
}
impl LayerClass {
pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
pub unsafe fn operator_index(this: *const Self, mut index: i32) -> *mut ObjectClass {
        return (*this).Items[(index) as usize];
    }
pub unsafe fn Add(this: *mut Self, mut object: *mut ObjectClass) -> i32 {
        if (((*this).ActiveCount) >= (64)) {
            return -1_i32;
        }
        (*this).Items[((*this).ActiveCount) as usize] = object;
        return (*this).ActiveCount.postfix_inc();
    }
pub unsafe fn Delete(this: *mut Self, mut object: *mut ObjectClass) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ActiveCount)) {
                'for_body: {
                    if (((*this).Items[(i) as usize]) == (object)) {
                        {
                            let mut j: i32 = i;
                            'loop__3: while (((j) + (1)) < ((*this).ActiveCount)) {
                                'for_body_3: {
                                    (*this).Items[(j) as usize] =
                                        (*this).Items[((j) + (1)) as usize];
                                }
                                j.postfix_inc();
                            }
                        }
                        (*this).ActiveCount.postfix_dec();
                        return 1;
                    }
                }
                i.postfix_inc();
            }
        }
        return 0;
    }
pub unsafe fn Clear(this: *mut Self) {
        (*this).ActiveCount = 0;
    }
pub unsafe fn Init(this: *mut Self) {
        (*this).InitCount.postfix_inc();
        (unsafe { LayerClass::Clear(this) });
    }
pub unsafe fn One_Time(this: *mut Self) {
        (*this).OneTimeCount.postfix_inc();
    }
pub unsafe fn Code_Pointers(this: *mut Self) {}
pub unsafe fn Decode_Pointers(this: *mut Self) {}
pub unsafe fn Submit(this: *mut Self, mut object: *const ObjectClass, mut sort: bool) -> bool {
        (*this).SubmitCount.postfix_inc();
        if !(!(object).is_null()) {
            return false;
        }
        (unsafe { LayerClass::Add(this, (object as *mut ObjectClass)) });
        if sort {
            (unsafe { LayerClass::Sort(this) });
        }
        return true;
    }
pub unsafe fn Sorted_Add(this: *mut Self, mut object: *const ObjectClass) -> i32 {
        (*this).SortedAddCount.postfix_inc();
        if !(!(object).is_null()) {
            return -1_i32;
        }
        (unsafe { LayerClass::Add(this, (object as *mut ObjectClass)) });
        (unsafe { LayerClass::Sort(this) });
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ActiveCount)) {
                'for_body: {
                    if ((((*this).Items[(i) as usize]).cast_const()) == (object)) {
                        return i;
                    }
                }
                i.postfix_inc();
            }
        }
        return -1_i32;
    }
pub unsafe fn Sort(this: *mut Self) {
        {
            let mut i: i32 = 1;
            'loop_: while ((i) < ((*this).ActiveCount)) {
                'for_body: {
                    let mut key: *mut ObjectClass = (*this).Items[(i) as usize];
                    let mut j: i32 = ((i) - (1));
                    'loop__4: while ((j) >= (0)) {
                        let mut a: u32 = (unsafe {
                            ObjectClass::Center_Coord(
                                &raw const (*((*this).Items[(j) as usize]).cast_const()),
                            )
                        });
                        let mut b: u32 = (unsafe {
                            ObjectClass::Center_Coord(&raw const (*(key).cast_const()))
                        });
                        let mut after: bool = (((unsafe { Coord_Y_33(a) }) as i32)
                            > ((unsafe { Coord_Y_33(b) }) as i32))
                            || ((((unsafe { Coord_Y_33(a) }) as i32)
                                == ((unsafe { Coord_Y_33(b) }) as i32))
                                && (((unsafe { Coord_X_32(a) }) as i32)
                                    > ((unsafe { Coord_X_32(b) }) as i32)));
                        if !(after) {
                            break;
                        }
                        (*this).Items[((j) + (1)) as usize] = (*this).Items[(j) as usize];
                        j.postfix_dec();
                    }
                    (*this).Items[((j) + (1)) as usize] = key;
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for LayerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: LayerClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct LogicClass {
    pub Items: [*mut ObjectClass; 64],
    pub ActiveCount: i32,
    pub OneTimeCount: i32,
    pub InitCount: i32,
    pub SubmitCount: i32,
    pub SortedAddCount: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TriggerClass {
    pub Id: i32,
    pub AttachCount: i32,
    pub Cell: i16,
    pub Class: *mut TriggerTypeClass,
}
impl Default for TriggerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TriggerPtr {
    pub Ptr: *mut TriggerClass,
}
impl TriggerPtr {
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return !(((*this).Ptr).is_null());
    }
    pub unsafe fn to_pmutTriggerClass(this: *const Self) -> *mut TriggerClass {
        return (*this).Ptr;
    }
    pub unsafe fn operator_assign_4(
        this: *mut Self,
        mut trigger: *mut TriggerClass,
    ) -> *mut TriggerPtr {
        (*this).Ptr = trigger;
        return &mut (*this);
    }
}
impl Default for TriggerPtr {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerPtr = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CellClass {
    pub ID: i16,
    pub IsPlot: bool,
    pub IsCursorHere: bool,
    pub IsMapped: bool,
    pub IsVisible: bool,
    pub IsWaypoint: bool,
    pub IsRadarCursor: bool,
    pub IsFlagged: bool,
    pub IsToShroud: bool,
    pub IsTrigger: bool,
    pub GenerallyClear: bool,
    pub CellTerrainVal: i32,
    pub Zones: [u8; 4],
    pub Jammed: u16,
    pub Trigger: TriggerPtr,
    pub TType: TemplateType,
    pub TIcon: u8,
    pub Overlay: OverlayType,
    pub OverlayData: u8,
    pub Smudge: SmudgeType,
    pub SmudgeData: u8,
    pub Owner: HousesType,
    pub InfType: HousesType,
    pub MappedMask: u32,
    pub VisibleMask: u32,
    pub Land: LandType,
    pub OverrideLand: LandType,
    pub ClearToMoveResult: bool,
    pub JammingFlag: bool,
    pub SpotFree: [bool; 5],
    pub ClosestFreeValue: u32,
    pub HasClosestFree: bool,
    pub TechnoPtr: *mut TechnoClass,
    pub BuildingPtr: *mut BuildingClass,
    pub ObjectPtr: *mut ObjectClass,
    pub RedrawCount: i32,
    pub LastRedrawArg: i32,
    pub DrawCount: i32,
    pub LastDrawX: i32,
    pub LastDrawY: i32,
    pub LastDrawFlag: i32,
}
impl CellClass {
pub unsafe fn Land_Type(this: *const Self) -> LandType {
        return (*this).Land;
    }
pub unsafe fn Cell_Techno(this: *const Self) -> *mut TechnoClass {
        return (*this).TechnoPtr;
    }
pub unsafe fn Cell_Building(this: *const Self) -> *mut BuildingClass {
        return (*this).BuildingPtr;
    }
pub unsafe fn Cell_Object(this: *const Self, mut x: i32, mut y: i32) -> *mut ObjectClass {
        return (*this).ObjectPtr;
    }
pub unsafe fn Is_Generally_Clear(this: *const Self) -> bool {
        return (*this).GenerallyClear;
    }
pub unsafe fn Cell_Terrain(this: *const Self) -> i32 {
        return (*this).CellTerrainVal;
    }
pub unsafe fn Is_Jamming(this: *const Self, mut house: *mut HouseClass) -> bool {
        return (*this).JammingFlag;
    }
pub unsafe fn Is_Mapped(this: *const Self, mut house: *mut HouseClass) -> bool {
        return (((((*this).MappedMask) >> (unsafe { House_Bit_204(house) })) & (1_u32))
            != (0_u32));
    }
pub unsafe fn Is_Visible(this: *const Self, mut house: *mut HouseClass) -> bool {
        return (((((*this).VisibleMask) >> (unsafe { House_Bit_204(house) })) & (1_u32))
            != (0_u32));
    }
pub unsafe fn Set_Mapped(this: *mut Self, mut house: *mut HouseClass, mut set: bool) {
        let mut bit: u32 = ((1_u32) << (unsafe { House_Bit_204(house) }));
        if set {
            (*this).MappedMask |= bit;
        } else {
            (*this).MappedMask &= !bit;
        }
    }
pub unsafe fn Set_Visible(this: *mut Self, mut house: *mut HouseClass, mut set: bool) {
        let mut bit: u32 = ((1_u32) << (unsafe { House_Bit_204(house) }));
        if set {
            (*this).VisibleMask |= bit;
        } else {
            (*this).VisibleMask &= !bit;
        }
    }
pub unsafe fn Is_Clear_To_Move(
        this: *const Self,
        mut loco: SpeedType,
        mut ignoreinfantry: bool,
        mut ignorevehicles: bool,
        mut zone: i32,
        mut check: MZoneType,
    ) -> bool {
        return (*this).ClearToMoveResult;
    }
pub unsafe fn Is_Spot_Free(this: *const Self, mut spot: i32) -> bool {
        if ((spot) < (0)) || ((spot) > (4)) {
            return false;
        }
        return (*this).SpotFree[(spot) as usize];
    }
pub unsafe fn Closest_Free_Spot(this: *const Self, mut coord: u32, mut any: bool) -> u32 {
        return if (*this).HasClosestFree {
            (*this).ClosestFreeValue
        } else {
            coord
        };
    }
pub unsafe fn Spot_Index(mut coord: u32) -> i32 {
        let mut rel: u32 = (unsafe { Coord_Fraction_38(coord) });
        if ((unsafe { Distance_53(rel, 8388736_u32) }) < (60)) {
            return 0;
        }
        let mut index: i32 = 0;
        if (((unsafe { Coord_X_32(rel) }) as i32) > (128)) {
            index |= 1;
        }
        if (((unsafe { Coord_Y_33(rel) }) as i32) > (128)) {
            index |= 2;
        }
        return ((index) + (1));
    }
pub unsafe fn Redraw_Objects(this: *mut Self, mut forced: bool) {
        (*this).RedrawCount.postfix_inc();
        (*this).LastRedrawArg = if forced { 1 } else { 0 };
    }
pub unsafe fn Draw_It_18(this: *mut Self, mut x: i32, mut y: i32) {
        (*this).DrawCount.postfix_inc();
        (*this).LastDrawX = x;
        (*this).LastDrawY = y;
        (*this).LastDrawFlag = 0;
    }
pub unsafe fn Draw_It_19(this: *mut Self, mut x: i32, mut y: i32, mut flag: bool) {
        (*this).DrawCount.postfix_inc();
        (*this).LastDrawX = x;
        (*this).LastDrawY = y;
        (*this).LastDrawFlag = if flag { 1 } else { 0 };
    }
}
impl Default for CellClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CellClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GadgetClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsSticky: bool,
    pub ZapCount: i32,
    pub ActionCount: i32,
    pub LastActionFlags: i32,
}
impl GadgetClass {
    pub unsafe fn construct_2(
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
        (&raw mut (*this).IsSticky).write(sticky);
        (&raw mut (*this).ZapCount).write(0);
        (&raw mut (*this).ActionCount).write(0);
        (&raw mut (*this).LastActionFlags).write(0);
    }
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        (&raw mut (*this).X).write(0);
        (&raw mut (*this).Y).write(0);
        (&raw mut (*this).Width).write(0);
        (&raw mut (*this).Height).write(0);
        (&raw mut (*this).Flags).write(0_u32);
        (&raw mut (*this).IsSticky).write(false);
        (&raw mut (*this).ZapCount).write(0);
        (&raw mut (*this).ActionCount).write(0);
        (&raw mut (*this).LastActionFlags).write(0);
    }
    pub unsafe fn Zap(this: *mut Self) {
        (*this).ZapCount.postfix_inc();
    }
    pub unsafe fn Action(this: *mut Self, mut flags: u32, key: *mut KeyNumType) -> i32 {
        (*this).ActionCount.postfix_inc();
        (*this).LastActionFlags = (flags as i32);
        return 0;
    }
    pub unsafe fn Set_Position(this: *mut Self, mut x: i32, mut y: i32) {
        (*this).X = x;
        (*this).Y = y;
    }
}
impl Default for GadgetClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GadgetClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GraphicBufferClass {
    pub W: i32,
    pub H: i32,
    pub DirectDraw: bool,
    pub LockCount: i32,
    pub UnlockCount: i32,
    pub BlitCount: i32,
    pub LastBlit: [i32; 6],
    pub DrawRectCount: i32,
    pub FillRectCount: i32,
    pub LastRect: [i32; 5],
}
impl GraphicBufferClass {
pub unsafe fn Get_Width(this: *const Self) -> i32 {
        return (*this).W;
    }
pub unsafe fn Get_Height(this: *const Self) -> i32 {
        return (*this).H;
    }
pub unsafe fn Get_IsDirectDraw(this: *const Self) -> bool {
        return (*this).DirectDraw;
    }
pub unsafe fn Lock(this: *mut Self) -> bool {
        (*this).LockCount.postfix_inc();
        return true;
    }
pub unsafe fn Unlock(this: *mut Self) {
        (*this).UnlockCount.postfix_inc();
    }
pub unsafe fn Blit_7(
        this: *mut Self,
        source: *mut GraphicBufferClass,
        mut sx: i32,
        mut sy: i32,
        mut dx: i32,
        mut dy: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (*this).BlitCount.postfix_inc();
        (*this).LastBlit[(0) as usize] = sx;
        (*this).LastBlit[(1) as usize] = sy;
        (*this).LastBlit[(2) as usize] = dx;
        (*this).LastBlit[(3) as usize] = dy;
        (*this).LastBlit[(4) as usize] = w;
        (*this).LastBlit[(5) as usize] = h;
    }
pub unsafe fn Blit_8(
        this: *mut Self,
        source: *mut GraphicBufferClass,
        mut sx: i32,
        mut sy: i32,
        mut dx: i32,
        mut dy: i32,
        mut w: i32,
        mut h: i32,
        mut flag: bool,
    ) {
        (unsafe { GraphicBufferClass::Blit_7(this, source, sx, sy, dx, dy, w, h) });
    }
pub unsafe fn Draw_Rect(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut color: i32,
    ) {
        (*this).DrawRectCount.postfix_inc();
        (*this).LastRect[(0) as usize] = x1;
        (*this).LastRect[(1) as usize] = y1;
        (*this).LastRect[(2) as usize] = x2;
        (*this).LastRect[(3) as usize] = y2;
        (*this).LastRect[(4) as usize] = color;
    }
pub unsafe fn Fill_Rect(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut color: i32,
    ) {
        (*this).FillRectCount.postfix_inc();
        (*this).LastRect[(0) as usize] = x1;
        (*this).LastRect[(1) as usize] = y1;
        (*this).LastRect[(2) as usize] = x2;
        (*this).LastRect[(3) as usize] = y2;
        (*this).LastRect[(4) as usize] = color;
    }
}
impl Default for GraphicBufferClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicBufferClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct PaletteClass {
    pub Data: [u8; 768],
}
impl PaletteClass {
    pub unsafe fn to_pmutu8(this: *mut Self) -> *mut u8 {
        return (*this).Data.as_mut_ptr();
    }
    pub unsafe fn to_pconstu8(this: *const Self) -> *const u8 {
        return (*this).Data.as_ptr();
    }
    pub unsafe fn Get_Data_4(this: *mut Self) -> *mut u8 {
        return (*this).Data.as_mut_ptr();
    }
    pub unsafe fn Get_Data_5(this: *const Self) -> *const u8 {
        return (*this).Data.as_ptr();
    }
}
impl Default for PaletteClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PaletteClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RemapControlType {
    pub RemapTable: [u8; 256],
}
impl Default for RemapControlType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RemapControlType = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TLucentType {
    pub Source: i32,
    pub Dest: i32,
    pub Translucency: i32,
    pub Padding: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TheaterDataType {
    pub Name: [c_char; 16],
    pub Root: [c_char; 10],
    pub Suffix: [c_char; 4],
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Buffer {
    pub Data: [u8; 64],
}
impl Default for Buffer {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Buffer = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MFCD {
    pub Name: [c_char; 64],
    pub CacheCount: i32,
    pub CacheResult: i32,
}
impl MFCD {
pub unsafe fn construct_1(
        this: *mut Self,
        mut name: *const c_char,
        mut key: *mut c_void,
    ) {
        (&raw mut (*this).Name).write([(0 as c_char); 64]);
        (&raw mut (*this).CacheCount).write(0);
        (&raw mut (*this).CacheResult).write(1);
        (*this).Name[(0) as usize] = (0 as c_char);
        (unsafe {
            let _dst: *mut c_char = (*this).Name.as_mut_ptr();
            let _cap: i32 = (::std::mem::size_of::<[c_char; 64]>() as i32);
            Copy_Name_80(_dst, name, _cap)
        });
    }
pub unsafe fn Cache_3(this: *mut Self, mut buffer: *mut c_void) -> bool {
        (*this).CacheCount.postfix_inc();
        return (((*this).CacheResult) != (0));
    }
pub unsafe fn Retrieve(mut name: *const c_char) -> *const c_void {
        (*Stub_RetrieveCount_148_get_mut()).postfix_inc();
        (unsafe {
            let _dst: *mut c_char =
                (*Stub_LastRetrieveName_149_get_mut())
                    .as_mut_ptr();
            let _cap: i32 = (::std::mem::size_of::<[c_char; 64]>() as i32);
            Copy_Name_80(_dst, name, _cap)
        });
        return ((unsafe { Dummy_Iconset_Ptr_216() }) as *const c_void);
    }
pub unsafe fn Cache_4(this: *mut Self) -> bool {
        (*this).CacheCount.postfix_inc();
        return (((*this).CacheResult) != (0));
    }
}
impl Default for MFCD {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MFCD = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RawFileClass {
    pub Name: [c_char; 64],
    pub Available: bool,
}
impl RawFileClass {
    pub unsafe fn construct(this: *mut Self, mut name: *const c_char) {
        (&raw mut (*this).Name).write([(0 as c_char); 64]);
        (&raw mut (*this).Available).write(false);
        (*this).Name[(0) as usize] = (0 as c_char);
        (unsafe {
            let _dst: *mut c_char = (*this).Name.as_mut_ptr();
            let _cap: i32 = (::std::mem::size_of::<[c_char; 64]>() as i32);
            Copy_Name_80(_dst, name, _cap)
        });
    }
    pub unsafe fn Is_Available(this: *const Self) -> bool {
        return (*this).Available;
    }
}
impl Default for RawFileClass {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCINIClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ScenarioClass {
    pub Theater: TheaterType,
    pub Waypoint: [i16; 128],
    pub Views: [i16; 4],
}
impl Default for ScenarioClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScenarioClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NodePlayerRec {
    pub ID: HousesType,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NodeNameType {
    pub Player: NodePlayerRec,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct PlayerList {
    pub Items: [*mut NodeNameType; 16],
    pub Storage: [NodeNameType; 16],
    pub ActiveCount: i32,
}
impl PlayerList {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn operator_index(this: *const Self, mut index: i32) -> *mut NodeNameType {
        return (*this).Items[(index) as usize];
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut NodeNameType {
        return (*this).Items[(index) as usize];
    }
}
impl Default for PlayerList {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PlayerList = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MessageListClass {
    pub NumMessagesValue: i32,
}
impl MessageListClass {
    pub unsafe fn Num_Messages(this: *const Self) -> i32 {
        return (*this).NumMessagesValue;
    }
}
impl Default for MessageListClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MessageListClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SessionClass {
    pub Type: GameType,
    pub Players: PlayerList,
    pub Messages: MessageListClass,
}
impl Default for SessionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SessionClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RulesClass {
    pub IsAllyReveal: bool,
}
impl Default for RulesClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RulesClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct OptionsClass {
    pub FixupCount: i32,
}
impl OptionsClass {
    pub unsafe fn Fixup_Palette(this: *mut Self) {
        (*this).FixupCount.postfix_inc();
    }
}
impl Default for OptionsClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OptionsClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub type EventClass_EventType = u32;
pub const EventClass_EventType_PLACE: EventClass_EventType = 0;
pub const EventClass_EventType_REPAIR: EventClass_EventType = 1;
pub const EventClass_EventType_SELL: EventClass_EventType = 2;
pub const EventClass_EventType_SELLCELL: EventClass_EventType = 3;
pub const EventClass_EventType_SPECIAL_PLACE: EventClass_EventType = 4;
pub const EventClass_EventType_OTHER: EventClass_EventType = 5;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct EventClass {
    pub Type: i32,
    pub Param1: i64,
    pub Param2: i64,
}
impl EventClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut type_: EventClass_EventType,
        mut id: RTTIType,
        mut cell: i16,
    ) {
        (&raw mut (*this).Type).write((type_ as i32));
        (&raw mut (*this).Param1).write((id as i64));
        (&raw mut (*this).Param2).write((cell as i64));
    }
    pub unsafe fn construct_2(this: *mut Self, mut type_: EventClass_EventType, mut target: i64) {
        (&raw mut (*this).Type).write((type_ as i32));
        (&raw mut (*this).Param1).write((target as i64));
        (&raw mut (*this).Param2).write(0_i64);
    }
    pub unsafe fn construct_3(this: *mut Self, mut type_: EventClass_EventType, mut cell: i16) {
        (&raw mut (*this).Type).write((type_ as i32));
        (&raw mut (*this).Param1).write((cell as i64));
        (&raw mut (*this).Param2).write(0_i64);
    }
    pub unsafe fn construct_4(
        this: *mut Self,
        mut type_: EventClass_EventType,
        mut special: SpecialWeaponType,
        mut cell: i16,
    ) {
        (&raw mut (*this).Type).write((type_ as i32));
        (&raw mut (*this).Param1).write((special as i64));
        (&raw mut (*this).Param2).write((cell as i64));
    }
}
impl Default for EventClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: EventClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct EventListClass {
    pub AddCount: i32,
    pub Last: EventClass,
}
impl EventListClass {
    pub unsafe fn Add(this: *mut Self, ev: *const EventClass) {
        (*this).AddCount.postfix_inc();
        (*this).Last = (*ev);
    }
    pub unsafe fn Stub_Reset(this: *mut Self) {
        (*this).AddCount = 0;
        (*this).Last.Type = (EventClass_EventType_OTHER as i32);
        (*this).Last.Param1 = 0_i64;
        (*this).Last.Param2 = 0_i64;
    }
}
impl Default for EventListClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: EventListClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ChronalVortexClass {
    pub SetRedrawCount: i32,
    pub RenderCount: i32,
}
impl ChronalVortexClass {
    pub unsafe fn Set_Redraw(this: *mut Self) {
        (*this).SetRedrawCount.postfix_inc();
    }
    pub unsafe fn Render(this: *mut Self) {
        (*this).RenderCount.postfix_inc();
    }
}
impl Default for ChronalVortexClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ChronalVortexClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct KeyboardClass {
    pub MouseQX: i32,
    pub MouseQY: i32,
}
impl Default for KeyboardClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: KeyboardClass = std::mem::zeroed();
                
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
    pub TotalValue: i64,
    pub IsSmall: bool,
    pub Array: VectorClass_CellClass_,
    pub XSize: i32,
    pub YSize: i32,
    pub Size: i32,
    pub GIsToRedraw: bool,
    pub GIsToUpdate: bool,
    pub OneTimeCount: i32,
    pub InitClearCount: i32,
    pub InitIOCount: i32,
    pub InitTheaterCount: i32,
    pub LastTheaterArg: i32,
    pub AICount: i32,
    pub DrawItCount: i32,
    pub FlagRedrawCount: i32,
    pub FlagRedrawLast: i32,
    pub AddButtonCount: i32,
    pub SetDefaultMouseCount: i32,
    pub LastMouseShape: i32,
    pub LastMouseSmall: i32,
    pub RevertMouseCount: i32,
    pub InitCount: i32,
    pub LastInitTheater: i32,
    pub CloseObjectCount: i32,
    pub CloseObjectValue: *mut ObjectClass,
    pub ReadBinaryCount: i32,
    pub WriteBinaryCount: i32,
    pub WriteBinaryValue: i32,
    pub SetMapDimsCount: i32,
    pub TabHeight: i32,
}
impl MapClass {
pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        (&raw mut (*this).MapCellX).write(0_i32);
        (&raw mut (*this).MapCellY).write(0_i32);
        (&raw mut (*this).MapCellWidth).write(0_i32);
        (&raw mut (*this).MapCellHeight).write(0_i32);
        (&raw mut (*this).TotalValue).write(0_i64);
        (&raw mut (*this).IsSmall).write(false);
        (&raw mut (*this).Array).write(<VectorClass_CellClass_>::default());
        (&raw mut (*this).XSize).write(0_i32);
        (&raw mut (*this).YSize).write(0_i32);
        (&raw mut (*this).Size).write(0_i32);
        (&raw mut (*this).GIsToRedraw).write(false);
        (&raw mut (*this).GIsToUpdate).write(false);
        (&raw mut (*this).OneTimeCount).write(0_i32);
        (&raw mut (*this).InitClearCount).write(0_i32);
        (&raw mut (*this).InitIOCount).write(0_i32);
        (&raw mut (*this).InitTheaterCount).write(0_i32);
        (&raw mut (*this).LastTheaterArg).write(0_i32);
        (&raw mut (*this).AICount).write(0_i32);
        (&raw mut (*this).DrawItCount).write(0_i32);
        (&raw mut (*this).FlagRedrawCount).write(0_i32);
        (&raw mut (*this).FlagRedrawLast).write(0_i32);
        (&raw mut (*this).AddButtonCount).write(0_i32);
        (&raw mut (*this).SetDefaultMouseCount).write(0_i32);
        (&raw mut (*this).LastMouseShape).write(0_i32);
        (&raw mut (*this).LastMouseSmall).write(0_i32);
        (&raw mut (*this).RevertMouseCount).write(0_i32);
        (&raw mut (*this).InitCount).write(0_i32);
        (&raw mut (*this).LastInitTheater).write(0_i32);
        (&raw mut (*this).CloseObjectCount).write(0_i32);
        (&raw mut (*this).CloseObjectValue).write(std::ptr::null_mut());
        (&raw mut (*this).ReadBinaryCount).write(0_i32);
        (&raw mut (*this).WriteBinaryCount).write(0_i32);
        (&raw mut (*this).WriteBinaryValue).write(0_i32);
        (&raw mut (*this).SetMapDimsCount).write(0_i32);
        (&raw mut (*this).TabHeight).write(0_i32);
    }
pub unsafe fn Get_Mouse_Shape(this: *const Self) -> MouseType {
        return MouseType_MOUSE_NORMAL;
    }
pub unsafe fn Code_Pointers(this: *mut Self) {}
pub unsafe fn Decode_Pointers(this: *mut Self) {}
pub unsafe fn Get_Tab_Height(this: *const Self) -> i32 {
        return ((*this).TabHeight);
    }
pub unsafe fn operator_index_26(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return &mut (*(unsafe {
            VectorClass_CellClass_::operator_index_6(&raw mut (*this).Array, (cell as i32))
        }));
    }
pub unsafe fn operator_index_27(this: *const Self, mut cell: i16) -> *const CellClass {
        return &(*(unsafe {
            VectorClass_CellClass_::operator_index_7(&raw const (*this).Array, (cell as i32))
        }));
    }
pub unsafe fn ID_28(this: *mut Self, mut ptr: *const CellClass) -> i32 {
        return (unsafe { VectorClass_CellClass_::ID_8(&raw const (*this).Array, ptr) });
    }
pub unsafe fn ID_29(this: *mut Self, mut ptr: *const CellClass) -> i32 {
        return (unsafe { VectorClass_CellClass_::ID_9(&raw const (*this).Array, ptr) });
    }
pub unsafe fn One_Time(this: *mut Self) {
        (*this).OneTimeCount.postfix_inc();
        if !((unsafe { VectorClass_CellClass_::Is_Allocated(&raw const (*this).Array) }) != 0) {
            (unsafe { VectorClass_CellClass_::Resize(&raw mut (*this).Array, ((128) * (128))) });
        }
    }
pub unsafe fn Init_Clear(this: *mut Self) {
        (*this).InitClearCount.postfix_inc();
        (*this).GIsToRedraw = false;
        (*this).GIsToUpdate = false;
    }
pub unsafe fn Init_IO(this: *mut Self) {
        (*this).InitIOCount.postfix_inc();
    }
pub unsafe fn Init_Theater(this: *mut Self, mut theater: TheaterType) {
        (*this).InitTheaterCount.postfix_inc();
        (*this).LastTheaterArg = (theater as i32);
    }
pub unsafe fn Init(this: *mut Self, mut theater: TheaterType) {
        (*this).InitCount.postfix_inc();
        (*this).LastInitTheater = (theater as i32);
    }
pub unsafe fn AI(this: *mut Self, input: *mut KeyNumType, mut x: i32, mut y: i32) {
        (*this).AICount.postfix_inc();
    }
pub unsafe fn Draw_It(this: *mut Self, mut complete: bool) {
        (*this).DrawItCount.postfix_inc();
    }
pub unsafe fn Flag_To_Redraw(this: *mut Self, mut complete: bool) {
        (*this).FlagRedrawCount.postfix_inc();
        (*this).FlagRedrawLast = if complete { 1 } else { 0 };
        (*this).GIsToRedraw = true;
        if complete {
            (*this).GIsToUpdate = true;
        }
    }
pub unsafe fn Add_A_Button(this: *mut Self, gadget: *mut GadgetClass) {
        (*this).AddButtonCount.postfix_inc();
        (*Buttons_98_get_mut()) = (gadget);
    }
pub unsafe fn Remove_A_Button(this: *mut Self, gadget: *mut GadgetClass) {
        if ((*Buttons_98_get_mut()) == (gadget)) {
            (*Buttons_98_get_mut()) = std::ptr::null_mut();
        }
    }
pub unsafe fn Set_Default_Mouse(this: *mut Self, mut mouse: MouseType, mut wsmall: bool) {
        (*this).SetDefaultMouseCount.postfix_inc();
        (*this).LastMouseShape = (mouse as i32);
        (*this).LastMouseSmall = if wsmall { 1 } else { 0 };
    }
pub unsafe fn Override_Mouse_Shape(
        this: *mut Self,
        mut mouse: MouseType,
        mut wsmall: bool,
    ) -> bool {
        return false;
    }
pub unsafe fn Revert_Mouse_Shape(this: *mut Self) {
        (*this).RevertMouseCount.postfix_inc();
        (*this).LastMouseShape = (MouseType_MOUSE_NORMAL as i32);
    }
pub unsafe fn Mouse_Small(this: *mut Self, mut wsmall: bool) {
        (*this).IsSmall = wsmall;
    }
pub unsafe fn In_Radar(this: *const Self, mut cell: i16) -> bool {
        if ((cell as i32) < (0)) || ((cell as i32) >= ((128) * (128))) {
            return false;
        }
        let mut x: i32 = (unsafe { Cell_X_28(cell) });
        let mut y: i32 = (unsafe { Cell_Y_29(cell) });
        return ((((x) >= ((*this).MapCellX))
            && ((x) < (((*this).MapCellX) + ((*this).MapCellWidth))))
            && ((y) >= ((*this).MapCellY)))
            && ((y) < (((*this).MapCellY) + ((*this).MapCellHeight)));
    }
pub unsafe fn Close_Object(this: *const Self, mut coord: u32) -> *mut ObjectClass {
        return (*this).CloseObjectValue;
    }
pub unsafe fn Set_Map_Dimensions(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (*this).SetMapDimsCount.postfix_inc();
        (*this).MapCellX = x;
        (*this).MapCellY = y;
        (*this).MapCellWidth = w;
        (*this).MapCellHeight = h;
        (*this).XSize = w;
        (*this).YSize = h;
        (*this).Size = ((w) * (h));
    }
pub unsafe fn Read_Binary(this: *mut Self, straw: *mut BufferStraw) -> bool {
        (*this).ReadBinaryCount.postfix_inc();
        return true;
    }
pub unsafe fn Write_Binary(this: *mut Self, pipe: *mut BufferPipe) -> i32 {
        (*this).WriteBinaryCount.postfix_inc();
        return (*this).WriteBinaryValue;
    }
}
impl Default for MapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MapClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub type SourceType = c_char;
pub const SourceType_SOURCE_NONE: SourceType = -1;
pub const SourceType_SOURCE_FIRST: SourceType = 0;
pub const SourceType_SOURCE_NORTH: SourceType = 0;
pub const SourceType_SOURCE_EAST: SourceType = 1;
pub const SourceType_SOURCE_SOUTH: SourceType = 2;
pub const SourceType_SOURCE_WEST: SourceType = 3;
pub const SourceType_SOURCE_SHIPPING: SourceType = 4;
pub const SourceType_SOURCE_BEACH: SourceType = 5;
pub const SourceType_SOURCE_AIR: SourceType = 6;
pub const SourceType_SOURCE_VISIBLE: SourceType = 7;
pub const SourceType_SOURCE_ENEMYBASE: SourceType = 8;
pub const SourceType_SOURCE_HOMEBASE: SourceType = 9;
pub const SourceType_SOURCE_OCEAN: SourceType = 10;
pub const SourceType_SOURCE_COUNT: SourceType = 11;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCFileClass {
    pub Data: [u8; 8192],
    pub DataLen: i64,
    pub Pos: i64,
    pub NameBuf: [c_char; 260],
}
impl CCFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut filename: *const c_char) {
        (&raw mut (*this).Data).write([0_u8; 8192]);
        (&raw mut (*this).DataLen).write(0_i64);
        (&raw mut (*this).Pos).write(0_i64);
        (&raw mut (*this).NameBuf).write([(0 as c_char); 260]);
        {
            let mut __tmp_4 = { ((*this).Data.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_4 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 8192]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_4
        };
        if !(filename).is_null() {
            {
                (unsafe {
                    let ___dest: *mut c_char = (*this).NameBuf.as_mut_ptr();
                    let ___n: usize = (::std::mem::size_of::<[c_char; 260]>() as usize)
                        .wrapping_sub(1_usize);
                    cnc_strncpy(___dest, filename, ___n)
                });
                (*this).NameBuf[((::std::mem::size_of::<[c_char; 260]>() as usize)
                    .wrapping_sub(1_usize))] = (0 as c_char)
            };
        } else {
            (*this).NameBuf[(0) as usize] = (0 as c_char);
        }
    }
    pub unsafe fn Is_Available(this: *mut Self) -> i32 {
        return (1);
    }
    pub unsafe fn Open(this: *mut Self, mut rights: i32) -> i32 {
        (*this).Pos = 0_i64;
        return (1);
    }
    pub unsafe fn Close(this: *mut Self) {}
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut c_void, mut size: i64) -> i64 {
        let mut n: i64 = size;
        if ((((*this).Pos) + (n)) > ((*this).DataLen)) {
            n = (((*this).DataLen) - ((*this).Pos));
        }
        if ((n) < (0_i64)) {
            n = 0_i64;
        }
        {
            let mut __tmp_5 = {
                ((*this).Data.as_mut_ptr().offset(((*this).Pos) as isize) as *const c_void)
            };
            let mut __tmp_6 = { (n as usize) };
            if __tmp_6 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_5, buffer, __tmp_6)
            }
            buffer
        };
        (*this).Pos += n;
        return (n);
    }
    pub unsafe fn Write(this: *mut Self, mut buffer: *const c_void, mut size: i64) -> i64 {
        let mut n: i64 = size;
        if ((((*this).Pos) + (n)) > (::std::mem::size_of::<[u8; 8192]>() as i64)) {
            n = ((::std::mem::size_of::<[u8; 8192]>() as i64) - ((*this).Pos));
        }
        if ((n) < (0_i64)) {
            n = 0_i64;
        }
        {
            let mut __tmp_7 = {
                ((*this).Data.as_mut_ptr().offset(((*this).Pos) as isize) as *mut c_void)
            };
            let mut __tmp_8 = { (n as usize) };
            if __tmp_8 != 0 {
                ::std::ptr::copy_nonoverlapping(buffer, __tmp_7, __tmp_8)
            }
            __tmp_7
        };
        (*this).Pos += n;
        if (((*this).Pos) > ((*this).DataLen)) {
            (*this).DataLen = (*this).Pos;
        }
        return (n);
    }
    pub unsafe fn Size(this: *mut Self) -> i64 {
        return ((*this).DataLen);
    }
}
impl Default for CCFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCFileClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MixFileClass {
    pub Name: [c_char; 64],
    pub CacheCount: i32,
    pub CacheResult: i32,
}
impl MixFileClass {
pub unsafe fn construct(this: *mut Self, mut name: *const c_char) {}
pub unsafe fn Retrieve(mut name: *const c_char) -> *const c_void {
        return (unsafe { MFCD::Retrieve(name) });
    }
pub unsafe fn Cache_3(mut name: *const c_char) {}
pub unsafe fn Cache_4(this: *mut Self) {
        (*this).CacheCount.postfix_inc();
    }
pub unsafe fn Free_All() {}
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DisplayClass_TacticalClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsSticky: bool,
    pub ZapCount: i32,
    pub ActionCount: i32,
    pub LastActionFlags: i32,
}
impl Default for DisplayClass_TacticalClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DisplayClass_TacticalClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DisplayClass {
    pub MapCellX: i32,
    pub MapCellY: i32,
    pub MapCellWidth: i32,
    pub MapCellHeight: i32,
    pub TotalValue: i64,
    pub IsSmall: bool,
    pub Array: VectorClass_CellClass_,
    pub XSize: i32,
    pub YSize: i32,
    pub Size: i32,
    pub GIsToRedraw: bool,
    pub GIsToUpdate: bool,
    pub OneTimeCount: i32,
    pub InitClearCount: i32,
    pub InitIOCount: i32,
    pub InitTheaterCount: i32,
    pub LastTheaterArg: i32,
    pub AICount: i32,
    pub DrawItCount: i32,
    pub FlagRedrawCount: i32,
    pub FlagRedrawLast: i32,
    pub AddButtonCount: i32,
    pub SetDefaultMouseCount: i32,
    pub LastMouseShape: i32,
    pub LastMouseSmall: i32,
    pub RevertMouseCount: i32,
    pub InitCount: i32,
    pub LastInitTheater: i32,
    pub CloseObjectCount: i32,
    pub CloseObjectValue: *mut ObjectClass,
    pub ReadBinaryCount: i32,
    pub WriteBinaryCount: i32,
    pub WriteBinaryValue: i32,
    pub SetMapDimsCount: i32,
    pub TabHeight: i32,
    pub Theater: TheaterType,
    pub TacticalCoord: u32,
    pub TacLeptonWidth: i32,
    pub TacLeptonHeight: i32,
    pub ZoneCell: i16,
    pub ZoneOffset: i16,
    pub CursorSize: *const i16,
    pub CursorShapeSave: [i16; 256],
    pub ProximityCheck: bool,
    pub PendingObjectPtr: *mut ObjectClass,
    pub PendingObject: *const ObjectTypeClass,
    pub PendingHouse: HousesType,
    pub TacPixelX: i32,
    pub TacPixelY: i32,
    pub DesiredTacticalCoord: u32,
    pub IsToRedraw: u32,
    pub IsRepairMode: u32,
    pub IsSellMode: u32,
    pub IsTargettingMode: u32,
    pub IsRubberBand: u32,
    pub IsTentative: u32,
    pub IsShadowPresent: u32,
    pub BandX: i32,
    pub BandY: i32,
    pub NewX: i32,
    pub NewY: i32,
    pub SaveLoadPadding: [u8; 1024],
}
impl DisplayClass {
pub unsafe fn Help_Text(
        this: *mut Self,
        mut _a0: i32,
        mut _a1: i32,
        mut _a2: i32,
        mut _a3: i32,
        mut _a4: bool,
        mut _a5: i32,
    ) {
    }
pub unsafe fn Put_Place_Back(this: *mut Self, mut _a0: *mut TechnoClass) {}
pub unsafe fn Flag_Cell(this: *mut Self, mut cell: i16) {
        (unsafe { MapClass::Flag_To_Redraw(this as *mut MapClass, false) });
        (*this).IsToRedraw = (true as u32);
        (*(unsafe {
            BooleanVectorClass::operator_index_8(
                &raw mut (*CellRedraw_134_get_mut()),
                (cell as i32),
            )
        })) = true;
    }
pub unsafe fn Is_Cell_Flagged(this: *const Self, mut cell: i16) -> bool {
        return (unsafe {
            BooleanVectorClass::Is_True(
                &raw const (*CellRedraw_134_get_mut()),
                (cell as i32),
            )
        });
    }
pub unsafe fn Get_Mouse_Shape(this: *const Self) -> MouseType {
        return MouseType_MOUSE_NORMAL;
    }
pub unsafe fn One_Time(this: *mut Self) {
        (unsafe {
            DisplayClass::Set_View_Dimensions(
                this,
                0,
                (unsafe {
                    MapClass::Get_Tab_Height(
                        &raw const (*(Map_136_get_mut() as *mut DisplayClass as *const MapClass)),
                    )
                }),
                -1_i32,
                -1_i32,
            )
        });
        (unsafe { MapClass::One_Time(this as *mut MapClass) });
        (unsafe {
            BooleanVectorClass::Resize(
                &raw mut (*CellRedraw_134_get_mut()),
                (((128) * (128)) as u32),
            )
        });
        {
            let mut layer: LayerType = LayerType_LAYER_FIRST;
            'loop_: while ((layer as i32) < (LayerType_LAYER_COUNT as i32)) {
                'for_body: {
                    (unsafe {
                        LayerClass::One_Time(
                            &raw mut (*Layer_117_get_mut())
                                [(layer) as usize],
                        )
                    });
                }
                (unsafe {
                    let _n: *mut LayerType = &mut layer;
                    operator_post_inc_4(_n, 0)
                });
            }
        }
        (*TransIconset_128_get_mut()) =
            (unsafe { MixFileClass::Retrieve(c"TRANS.ICN".as_ptr()) });
        (*ShadowShapes_132_get_mut()) =
            (unsafe { MixFileClass::Retrieve(c"SHADOW.SHP".as_ptr()) });
        (unsafe {
            DisplayClass::Set_View_Dimensions(
                this,
                0,
                (unsafe {
                    MapClass::Get_Tab_Height(
                        &raw const (*(Map_136_get_mut() as *mut DisplayClass as *const MapClass)),
                    )
                }),
                -1_i32,
                -1_i32,
            )
        });
        let mut hindex: HousesType = (0 as c_char);
        let mut fade: i32 = 0_i32;
        fade = 0;
        'loop_: while ((fade) < (3)) {
            'for_body: {
                hindex = HousesType_HOUSE_FIRST;
                'loop__5: while ((hindex as i32) < (HousesType_HOUSE_COUNT as i32)) {
                    'for_body_4: {
                        let mut color: i32 = 0_i32;
                        'switch: {
                            match { fade } {
                                __v if __v == 0 => {
                                    color = 0;
                                    'loop__6: while ((color) < (256)) {
                                        'for_body_5: {
                                            (*RemapTables_121_get_mut())[(hindex) as usize]
                                                [(fade) as usize]
                                                [(color) as usize] = (color as u8);
                                        }
                                        color.postfix_inc();
                                    }
                                    break 'switch;
                                }
                                __v if __v == 1 => {
                                    (unsafe {
                                        Mem_Copy_0(
                                            ((*FadingLight_120_get_mut())
                                            .as_mut_ptr()
                                                as *mut c_void),
                                            ((*RemapTables_121_get_mut())[(hindex) as usize]
                                                [(fade) as usize]
                                                .as_mut_ptr()
                                                as *const c_void),
                                            256_i64,
                                        )
                                    });
                                    break 'switch;
                                }
                                __v if __v == 2 => {
                                    (unsafe {
                                        Mem_Copy_0(
                                            ((*FadingShade_119_get_mut())
                                            .as_mut_ptr()
                                                as *mut c_void),
                                            ((*RemapTables_121_get_mut())[(hindex) as usize]
                                                [(fade) as usize]
                                                .as_mut_ptr()
                                                as *const c_void),
                                            256_i64,
                                        )
                                    });
                                    break 'switch;
                                }
                                _ => {}
                            }
                        };
                        if (((((((hindex as i32) * (3)) + (fade)) * (256))
                            + (((hindex as i32) + (11)) * (16)))
                            + (16))
                            <= (::std::mem::size_of::<[[[u8; 256]; 3]; 10]>() as i32))
                        {
                            (unsafe {
                                let _base = (*RemapTables_121_get_mut()).as_mut_ptr() as *mut u8;
                            let _row = ((hindex as usize) * 3 + (fade as usize)) * 256;
                            let _doff = _row + (((hindex as i32) + (11)) * (16)) as usize;
                            let _soff = _row + (((0) + (11)) * (16)) as usize;
                            if _doff + 16 <= 7680 { std::ptr::copy(_base.add(_soff), _base.add(_doff), 16) }
                            });
                        }
                    }
                    (unsafe {
                        let _ht: *mut HousesType = &mut hindex;
                        operator_post_inc_2(_ht, 0)
                    });
                }
            }
            fade.postfix_inc();
        }
    }
pub unsafe fn Init_Clear(this: *mut Self) {
        (unsafe { MapClass::Init_Clear(this as *mut MapClass) });
        (*this).PendingObjectPtr = std::ptr::null_mut();
        (*this).PendingObject = std::ptr::null();
        (*this).PendingHouse = HousesType_HOUSE_NONE;
        (*this).CursorSize = std::ptr::null();
        (*this).IsTargettingMode = (false as u32);
        (*this).IsRepairMode = (false as u32);
        (*this).IsRubberBand = (false as u32);
        (*this).IsTentative = (false as u32);
        (*this).IsSellMode = (false as u32);
        {
            let mut layer: LayerType = LayerType_LAYER_FIRST;
            'loop_: while ((layer as i32) < (LayerType_LAYER_COUNT as i32)) {
                'for_body: {
                    (unsafe {
                        LayerClass::Init(
                            &raw mut (*Layer_117_get_mut())
                                [(layer) as usize],
                        )
                    });
                }
                (unsafe {
                    let _n: *mut LayerType = &mut layer;
                    operator_post_inc_4(_n, 0)
                });
            }
        }
    }
pub unsafe fn Init_IO(this: *mut Self) {
        (unsafe { MapClass::Init_IO(this as *mut MapClass) });
        if !(*Debug_Map_84_get_mut()) {
            (unsafe {
                GadgetClass::Zap(
                    &raw mut (*(TacButton_131_get_mut() as *mut DisplayClass_TacticalClass as *mut GadgetClass)),
                )
            });
            (unsafe {
                MapClass::Add_A_Button(this as *mut MapClass,
                    (TacButton_131_get_mut() as *mut DisplayClass_TacticalClass as *mut GadgetClass),
                )
            });
        }
    }
pub unsafe fn Init_Theater(this: *mut Self, mut theater: TheaterType) {
        let mut fullname: [c_char; 16] = [(0 as c_char); 16];
        let mut iconname: [c_char; 16] = [(0 as c_char); 16];
        (unsafe { MapClass::Init_Theater(this as *mut MapClass, theater) });
        (*this).Theater = theater;
        (unsafe {
            cnc_sprintf(
                fullname.as_mut_ptr(),
                c"%s.MIX".as_ptr(),
                Box::new([CrtArg::Str(((*Theaters_76_get_mut())[((*this).Theater) as usize].Root.as_ptr()))]),
            )
        });
        if (((*this).Theater as i32)
            != ((*LastTheater_79_get_mut()) as i32))
        {
            if !(*TheaterData_81_get_mut()).is_null() {
                {
                    let mut __p = (*TheaterData_81_get_mut());
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
            }
            (*TheaterData_81_get_mut()) = {
                let mut __p: *mut MFCD = Box::leak(Box::new(std::mem::zeroed()));
                MixFileClass::construct(__p as *mut MixFileClass, (fullname.as_mut_ptr()).cast_const());
                __p
            };
            (unsafe {
                MFCD::Cache_4(
                    &raw mut (*(*TheaterData_81_get_mut())),
                )
            });
        }
        (unsafe {
            cnc_sprintf(
                fullname.as_mut_ptr(),
                c"%s.MIX".as_ptr(),
                Box::new([CrtArg::Str(((*Theaters_76_get_mut())[((*this).Theater) as usize].Root.as_ptr()))]),
            )
        });
        (unsafe { cnc_strcpy(iconname.as_mut_ptr(), (fullname.as_mut_ptr()).cast_const()) });
        (unsafe {
            cnc_strcpy(
                (&mut iconname[(4) as usize] as *mut c_char),
                c"ICNH.MIX".as_ptr(),
            )
        });
        if (((*this).Theater as i32)
            != ((*LastTheater_79_get_mut()) as i32))
        {
            if !(*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterIcons_250)).is_null() {
                {
                    let mut __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterIcons_250));
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterIcons_250)) = {
                let mut __p: *mut MixFileClass = Box::leak(Box::new(std::mem::zeroed()));
                MixFileClass::construct(__p, (iconname.as_mut_ptr()).cast_const());
                __p
            };
            (unsafe {
                MixFileClass::Cache_4(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterIcons_250))),
                )
            });
        }
        (unsafe {
            cnc_sprintf(
                fullname.as_mut_ptr(),
                c"%s.PAL".as_ptr(),
                Box::new([CrtArg::Str(((*Theaters_76_get_mut())[(theater) as usize].Root.as_ptr()))]),
            )
        });
        let mut ptr: *const c_void =
            (unsafe { MixFileClass::Retrieve((fullname.as_mut_ptr()).cast_const()) });
        (unsafe {
            Mem_Copy_0(
                (ptr as *mut c_void),
                ((unsafe {
                    PaletteClass::to_pmutu8(
                        &raw mut (*GamePalette_73_get_mut()),
                    )
                }) as *const c_void),
                256_i64,
            )
        });
        (unsafe {
            let _dst: *mut c_void = ((unsafe {
                PaletteClass::to_pmutu8(
                    &raw mut (*GamePalette_73_get_mut()),
                )
            }) as *mut c_void);
            let _src: *const c_void = ((unsafe {
                PaletteClass::to_pmutu8(
                    &raw mut (*OriginalPalette_74_get_mut()),
                )
            }) as *const c_void);
            Mem_Copy_0(_dst, _src, 256_i64)
        });
        {
            let mut __tmp_0: CCFileClass = std::mem::zeroed();
            (unsafe {
                let _buffer: *mut c_void =
                    ((*FadingGreen_122_get_mut()).as_mut_ptr()
                        as *mut c_void);
                let _size: i64 = (::std::mem::size_of::<[u8; 256]>() as i64);
                CCFileClass::Read(
                    &mut (*{
                        CCFileClass::construct_1(
                            &raw mut __tmp_0,
                            (unsafe { Fading_Table_Name_237(c"GREEN".as_ptr(), theater) }),
                        );
                        &mut __tmp_0
                    }),
                    _buffer,
                    _size,
                )
            })
        };
        if ((theater as i32) == (TheaterType_THEATER_DESERT as i32)) {
            (*FadingGreen_122_get_mut())[(196) as usize] =
                160_u8;
        }
        {
            let mut __tmp_1: CCFileClass = std::mem::zeroed();
            (unsafe {
                let _buffer: *mut c_void = ((*FadingYellow_123_get_mut())
                .as_mut_ptr()
                    as *mut c_void);
                let _size: i64 = (::std::mem::size_of::<[u8; 256]>() as i64);
                CCFileClass::Read(
                    &mut (*{
                        CCFileClass::construct_1(
                            &raw mut __tmp_1,
                            (unsafe { Fading_Table_Name_237(c"YELLOW".as_ptr(), theater) }),
                        );
                        &mut __tmp_1
                    }),
                    _buffer,
                    _size,
                )
            })
        };
        {
            let mut __tmp_2: CCFileClass = std::mem::zeroed();
            (unsafe {
                let _buffer: *mut c_void =
                    ((*FadingRed_124_get_mut()).as_mut_ptr()
                        as *mut c_void);
                let _size: i64 = (::std::mem::size_of::<[u8; 256]>() as i64);
                CCFileClass::Read(
                    &mut (*{
                        CCFileClass::construct_1(
                            &raw mut __tmp_2,
                            (unsafe { Fading_Table_Name_237(c"RED".as_ptr(), theater) }),
                        );
                        &mut __tmp_2
                    }),
                    _buffer,
                    _size,
                )
            })
        };
        {
            let mut __tmp_3: CCFileClass = std::mem::zeroed();
            (unsafe {
                let _buffer: *mut c_void =
                    ((*MouseTranslucentTable_127_get_mut())
                        .as_mut_ptr() as *mut c_void);
                let _size: i64 = (::std::mem::size_of::<[u8; 1280]>() as i64);
                CCFileClass::Read(
                    &mut (*{
                        CCFileClass::construct_1(
                            &raw mut __tmp_3,
                            (unsafe { Fading_Table_Name_237(c"MOUSE".as_ptr(), theater) }),
                        );
                        &mut __tmp_3
                    }),
                    _buffer,
                    _size,
                )
            })
        };
        {
            let mut __tmp_4: CCFileClass = std::mem::zeroed();
            (unsafe {
                let _buffer: *mut c_void =
                    ((*TranslucentTable_125_get_mut())
                        .as_mut_ptr() as *mut c_void);
                let _size: i64 = (::std::mem::size_of::<[u8; 3584]>() as i64);
                CCFileClass::Read(
                    &mut (*{
                        CCFileClass::construct_1(
                            &raw mut __tmp_4,
                            (unsafe { Fading_Table_Name_237(c"TRANS".as_ptr(), theater) }),
                        );
                        &mut __tmp_4
                    }),
                    _buffer,
                    _size,
                )
            })
        };
        {
            let mut __tmp_5: CCFileClass = std::mem::zeroed();
            (unsafe {
                let _buffer: *mut c_void =
                    ((*WhiteTranslucentTable_126_get_mut())
                        .as_mut_ptr() as *mut c_void);
                let _size: i64 = (::std::mem::size_of::<[u8; 512]>() as i64);
                CCFileClass::Read(
                    &mut (*{
                        CCFileClass::construct_1(
                            &raw mut __tmp_5,
                            (unsafe { Fading_Table_Name_237(c"WHITE".as_ptr(), theater) }),
                        );
                        &mut __tmp_5
                    }),
                    _buffer,
                    _size,
                )
            })
        };
        {
            let mut __tmp_6: CCFileClass = std::mem::zeroed();
            (unsafe {
                let _buffer: *mut c_void =
                    ((*ShadowTrans_133_get_mut()).as_mut_ptr()
                        as *mut c_void);
                let _size: i64 = (::std::mem::size_of::<[u8; 1280]>() as i64);
                CCFileClass::Read(
                    &mut (*{
                        CCFileClass::construct_1(
                            &raw mut __tmp_6,
                            (unsafe { Fading_Table_Name_237(c"SHADOW".as_ptr(), theater) }),
                        );
                        &mut __tmp_6
                    }),
                    _buffer,
                    _size,
                )
            })
        };
        {
            let mut __tmp_7: CCFileClass = std::mem::zeroed();
            (unsafe {
                let _buffer: *mut c_void =
                    ((*UnitShadow_129_get_mut()).as_mut_ptr()
                        as *mut c_void);
                let _size: i64 = (::std::mem::size_of::<[u8; 512]>() as i64);
                CCFileClass::Read(
                    &mut (*{
                        CCFileClass::construct_1(
                            &raw mut __tmp_7,
                            (unsafe { Fading_Table_Name_237(c"UNITS".as_ptr(), theater) }),
                        );
                        &mut __tmp_7
                    }),
                    _buffer,
                    _size,
                )
            })
        };
        {
            let mut __tmp_8: CCFileClass = std::mem::zeroed();
            (unsafe {
                let _buffer: *mut c_void =
                    ((*FadingShade_119_get_mut()).as_mut_ptr()
                        as *mut c_void);
                let _size: i64 = (::std::mem::size_of::<[u8; 256]>() as i64);
                CCFileClass::Read(
                    &mut (*{
                        CCFileClass::construct_1(
                            &raw mut __tmp_8,
                            (unsafe { Fading_Table_Name_237(c"SHADE".as_ptr(), theater) }),
                        );
                        &mut __tmp_8
                    }),
                    _buffer,
                    _size,
                )
            })
        };
        {
            let mut __tmp_9: CCFileClass = std::mem::zeroed();
            (unsafe {
                let _buffer: *mut c_void =
                    ((*FadingLight_120_get_mut()).as_mut_ptr()
                        as *mut c_void);
                let _size: i64 = (::std::mem::size_of::<[u8; 256]>() as i64);
                CCFileClass::Read(
                    &mut (*{
                        CCFileClass::construct_1(
                            &raw mut __tmp_9,
                            (unsafe { Fading_Table_Name_237(c"LIGHT".as_ptr(), theater) }),
                        );
                        &mut __tmp_9
                    }),
                    _buffer,
                    _size,
                )
            })
        };
        (unsafe {
            Conquer_Build_Fading_Table_208(
                &(*GamePalette_73_get_mut()),
                (&mut (*SpecialGhost_130_get_mut())
                    [(256) as usize] as *mut u8),
                (ColorType_BLACK as i32),
                100,
            )
        });
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (256)) {
                'for_body: {
                    (*SpecialGhost_130_get_mut())
                        [(index) as usize] = 0_u8;
                }
                index.postfix_inc();
            }
        }
        (unsafe {
            Build_Fading_Table_207(
                (unsafe {
                    PaletteClass::to_pmutu8(
                        &raw mut (*GamePalette_73_get_mut()),
                    )
                })
                .cast_const(),
                (*FadingBrighten_118_get_mut()).as_mut_ptr(),
                (ColorType_WHITE as i32),
                25,
            )
        });
        (unsafe {
            OptionsClass::Fixup_Palette(
                &raw mut (*Options_94_get_mut()),
            )
        });
    }
pub unsafe fn Text_Overlap_List(
        this: *mut Self,
        mut text: *const c_char,
        mut x: i32,
        mut y: i32,
        mut lines: i32,
    ) -> *const i16 {
        if !(text).is_null() {
            let mut ptr: *mut i16 =
                (&mut (*_list_253_get_mut())[(0) as usize]
                    as *mut i16);
            let mut len: i32 = ((unsafe { String_Pixel_Width_174(text) }) + (24));
            let mut right: i32 = (((*this).TacPixelX)
                + (unsafe { Lepton_To_Pixel_45(((*this).TacLeptonWidth as u16)) }));
            if (((x) + (len))
                >= (((*this).TacPixelX)
                    + (unsafe { Lepton_To_Pixel_45(((*this).TacLeptonWidth as u16)) })))
            {
                len = ((right) - (x));
                (*ptr.postfix_inc()) = 32766_i16;
            }
            let mut height: i32 =
                (((((*FontHeight_112_get_mut()) * (lines))
                    + (23))
                    / (24))
                    * (24));
            if ((x) <= (right)) {
                let mut ul: i16 = (unsafe { DisplayClass::Click_Cell_Calc(this, x, ((y) - (1))) });
                let mut lr: i16 = (unsafe {
                    let _y: i32 = (unsafe {
                        Bound_246(
                            ((y) + (height)),
                            (*this).TacPixelY,
                            ((unsafe {
                                GraphicBufferClass::Get_Height(
                                    &raw const (*SeenBuff_69_get_mut()),
                                )
                            }) - (1)),
                        )
                    });
                    DisplayClass::Click_Cell_Calc(this, (((x) + (len)) - (1)), _y)
                });
                if ((ul as i32) == (-1_i32)) {
                    ul = (unsafe { DisplayClass::Click_Cell_Calc(this, x, y) });
                }
                if ((ul as i32) != (-1_i32)) && ((lr as i32) != (-1_i32)) {
                    {
                        let mut yy: i32 = (unsafe { Cell_Y_29(ul) });
                        'loop_: while ((yy) <= (unsafe { Cell_Y_29(lr) })) {
                            'for_body: {
                                {
                                    let mut xx: i32 = (unsafe { Cell_X_28(ul) });
                                    'loop__7: while ((xx) <= (unsafe { Cell_X_28(lr) })) {
                                        'for_body_6: {
                                            (*ptr.postfix_inc()) =
                                                ((((unsafe { XY_Cell_30(xx, yy) }) as i32)
                                                    - ((unsafe {
                                                        Coord_Cell_34((*this).TacticalCoord)
                                                    })
                                                        as i32))
                                                    as i16);
                                        }
                                        xx.postfix_inc();
                                    }
                                }
                            }
                            yy.postfix_inc();
                        }
                    }
                }
            }
            (*ptr) = 32767_i16;
        }
        return ((*_list_253_get_mut()).as_mut_ptr())
            .cast_const();
    }
pub unsafe fn Set_View_Dimensions(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut width: i32,
        mut height: i32,
    ) {
        if ((width) == (-1_i32)) {
            (*this).TacLeptonWidth = ((unsafe {
                Pixel_To_Lepton_46(
                    ((unsafe {
                        GraphicBufferClass::Get_Width(
                            &raw const (*SeenBuff_69_get_mut()),
                        )
                    }) - (x)),
                )
            }) as i32);
        } else {
            (*this).TacLeptonWidth = ((width) * (256));
        }
        if ((height) == (-1_i32)) {
            (*this).TacLeptonHeight = ((unsafe {
                Pixel_To_Lepton_46(
                    ((unsafe {
                        GraphicBufferClass::Get_Height(
                            &raw const (*SeenBuff_69_get_mut()),
                        )
                    }) - (y)),
                )
            }) as i32);
        } else {
            (*this).TacLeptonHeight = ((height) * (256));
        }
        let mut xx: i32 = 0;
        let mut yy: i32 = 0;
        (unsafe {
            let _w: i32 = (*this).TacLeptonWidth;
            let _h: i32 = (*this).TacLeptonHeight;
            let _width: i32 = (((*this).MapCellWidth) * (256));
            let _height: i32 = (((*this).MapCellHeight) * (256));
            Confine_Rect_168(
                (&mut xx as *mut i32),
                (&mut yy as *mut i32),
                _w,
                _h,
                _width,
                _height,
            )
        });
        (unsafe {
            let _coord: u32 = (unsafe {
                let _x: u16 = (((xx) + (((*this).MapCellX) * (256))) as u16);
                let _y: u16 = (((yy) + (((*this).MapCellY) * (256))) as u16);
                XY_Coord_31(_x, _y)
            });
            DisplayClass::Set_Tactical_Position(this, _coord)
        });
        (*this).TacPixelX = x;
        (*this).TacPixelY = y;
        (*WindowList_90_get_mut())
            [(WindowNumberType_WINDOW_TACTICAL) as usize][(WindowIndexType_WINDOWX) as usize] = x;
        (*WindowList_90_get_mut())
            [(WindowNumberType_WINDOW_TACTICAL) as usize][(WindowIndexType_WINDOWY) as usize] = y;
        (*WindowList_90_get_mut())
            [(WindowNumberType_WINDOW_TACTICAL) as usize][(WindowIndexType_WINDOWWIDTH) as usize] =
            (unsafe { Lepton_To_Pixel_45(((*this).TacLeptonWidth as u16)) });
        (*WindowList_90_get_mut())
            [(WindowNumberType_WINDOW_TACTICAL) as usize]
            [(WindowIndexType_WINDOWHEIGHT) as usize] =
            (unsafe { Lepton_To_Pixel_45(((*this).TacLeptonHeight as u16)) });
        if (((*Window_91_get_mut()) as i32)
            == (WindowNumberType_WINDOW_TACTICAL as i32))
        {
            (unsafe { Change_Window_228(0) });
            (unsafe {
                Change_Window_228(
                    ((*Window_91_get_mut()) as i32),
                )
            });
        }
        (*this).IsToRedraw = (true as u32);
        (unsafe { MapClass::Flag_To_Redraw(this as *mut MapClass, false) });
        (*TacButton_131_get_mut()).X = (*this).TacPixelX;
        (*TacButton_131_get_mut()).Y = (*this).TacPixelY;
        (*TacButton_131_get_mut()).Width =
            (unsafe { Lepton_To_Pixel_45(((*this).TacLeptonWidth as u16)) });
        (*TacButton_131_get_mut()).Height =
            (unsafe { Lepton_To_Pixel_45(((*this).TacLeptonHeight as u16)) });
    }
pub unsafe fn Set_Cursor_Shape(this: *mut Self, mut list: *const i16) {
        if !((*this).CursorSize).is_null() {
            (unsafe {
                let _pos: i16 = ((((*this).ZoneCell as i32) + ((*this).ZoneOffset as i32)) as i16);
                DisplayClass::Cursor_Mark(this, _pos, false)
            });
        }
        (*this).ZoneOffset = 0_i16;
        if !(list).is_null() {
            let mut w: i32 = 0_i32;
            let mut h: i32 = 0_i32;
            {
                let mut __tmp_10 = { (list as *const c_void) };
                if ::std::mem::size_of::<[i16; 50]>() != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        __tmp_10,
                        ((*_list_254_get_mut()).as_mut_ptr()
                            as *mut c_void),
                        ::std::mem::size_of::<[i16; 50]>(),
                    )
                }
                ((*_list_254_get_mut()).as_mut_ptr()
                    as *mut c_void)
            };
            (*this).CursorSize = ((*_list_254_get_mut())
                .as_mut_ptr())
            .cast_const();
            (unsafe {
                let _list: *const i16 = (*this).CursorSize;
                DisplayClass::Get_Occupy_Dimensions(this, &mut w, &mut h, _list)
            });
            (*this).ZoneOffset = (-((((h) / (2)) * (128)) + ((w) / (2))) as i16);
            (unsafe {
                let _pos: i16 = ((((*this).ZoneCell as i32) + ((*this).ZoneOffset as i32)) as i16);
                DisplayClass::Cursor_Mark(this, _pos, true)
            });
        } else {
            (*this).CursorSize = std::ptr::null();
        }
    }
pub unsafe fn Passes_Proximity_Check(
        this: *mut Self,
        mut object: *const ObjectTypeClass,
    ) -> bool {
        let mut ptr: *const i16 = std::ptr::null();
        if (*Debug_Map_84_get_mut()) {
            return (true);
        }
        if ((!(!(object).is_null())) || (!(!((*this).CursorSize).is_null())))
            || (((unsafe { ObjectTypeClass::What_Am_I(&raw const (*(object as *const ObjectTypeClass))) }) as i32)
                != (RTTIType_RTTI_BUILDINGTYPE as i32))
        {
            return (true);
        }
        ptr = (*this).CursorSize;
        'loop_: while (((*ptr) as i32) != (32767)) {
            let mut cell: i16 = (((((*this).ZoneCell as i32) + ((*this).ZoneOffset as i32))
                + ((*ptr.postfix_inc()) as i32)) as i16);
            {
                let mut facing: FacingType = FacingType_FACING_N;
                'loop__8: while ((facing as i32) < (FacingType_FACING_COUNT as i32)) {
                    'for_body: {
                        let mut newcell: i16 = (unsafe { Adjacent_Cell_50(cell, facing) });
                        if !(unsafe { MapClass::In_Radar(this as *mut MapClass, cell) }) {
                            return (false);
                        }
                        let mut base: *mut TechnoClass = (unsafe {
                            CellClass::Cell_Techno(
                                &raw const (*(unsafe {
                                    MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), newcell)
                                })),
                            )
                        });
                        if (((*(unsafe { MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), newcell) }))
                            .Owner as i32)
                            == ((*this).PendingHouse as i32))
                        {
                            return (true);
                        }
                        if ((!(base).is_null())
                            && (((unsafe { ObjectClass::What_Am_I(&raw const (*(base as *const ObjectClass))) }) as i32)
                                == (RTTIType_RTTI_BUILDING as i32)))
                            && (((*(*(*base).House).Class).House as i32)
                                == ((*this).PendingHouse as i32))
                        {
                            return (true);
                        }
                    }
                    (unsafe {
                        let _n: *mut FacingType = &mut facing;
                        operator_post_inc_8(_n, 0)
                    });
                }
            }
        }
        return (false);
    }
pub unsafe fn Set_Cursor_Pos(this: *mut Self, mut pos: i16) -> i16 {
        let mut prevpos: i16 = 0_i16;
        if ((pos as i32) == (-1_i32)) {
            pos = (unsafe {
                DisplayClass::Click_Cell_Calc(
                    this,
                    (unsafe { Get_Mouse_X_175() }),
                    (unsafe { Get_Mouse_Y_176() }),
                )
            });
        }
        if !(!((*this).CursorSize).is_null()) {
            prevpos = (*this).ZoneCell;
            (*this).ZoneCell = pos;
            return (prevpos);
        }
        let mut w: i32 = 0_i32;
        let mut h: i32 = 0_i32;
        (unsafe {
            let _list: *const i16 = (*this).CursorSize;
            DisplayClass::Get_Occupy_Dimensions(this, &mut w, &mut h, _list)
        });
        let mut x: i32 =
            (unsafe { Cell_X_28((((pos as i32) + ((*this).ZoneOffset as i32)) as i16)) });
        let mut y: i32 =
            (unsafe { Cell_Y_29((((pos as i32) + ((*this).ZoneOffset as i32)) as i16)) });
        if ((x) < (unsafe { Coord_XCell_39((*this).TacticalCoord) })) {
            x = (unsafe { Coord_XCell_39((*this).TacticalCoord) });
        }
        if ((y) < (unsafe { Coord_YCell_40((*this).TacticalCoord) })) {
            y = (unsafe { Coord_YCell_40((*this).TacticalCoord) });
        }
        if (((x) + (w))
            >= ((unsafe { Coord_XCell_39((*this).TacticalCoord) })
                + (unsafe { Lepton_To_Cell_44(((*this).TacLeptonWidth as u16)) })))
        {
            x = (((unsafe { Coord_XCell_39((*this).TacticalCoord) })
                + (unsafe { Lepton_To_Cell_44(((*this).TacLeptonWidth as u16)) }))
                - (w));
        }
        if (((y) + (h))
            >= ((unsafe { Coord_YCell_40((*this).TacticalCoord) })
                + (unsafe { Lepton_To_Cell_44(((*this).TacLeptonHeight as u16)) })))
        {
            x = (((unsafe { Coord_YCell_40((*this).TacticalCoord) })
                + (unsafe { Lepton_To_Cell_44(((*this).TacLeptonHeight as u16)) }))
                - (h));
        }
        pos = ((((unsafe { XY_Cell_30(x, y) }) as i32) - ((*this).ZoneOffset as i32)) as i16);
        if ((pos as i32) == ((*this).ZoneCell as i32)) {
            return (pos);
        }
        prevpos = (*this).ZoneCell;
        if !((*this).CursorSize).is_null() {
            if ((pos as i32) != ((*this).ZoneCell as i32))
                && (((*this).ZoneCell as i32) != (-1_i32))
            {
                (unsafe {
                    let _pos: i16 =
                        ((((*this).ZoneCell as i32) + ((*this).ZoneOffset as i32)) as i16);
                    DisplayClass::Cursor_Mark(this, _pos, false)
                });
            }
            if ((pos as i32) != (-1_i32)) {
                (unsafe {
                    let _pos: i16 = (((pos as i32) + ((*this).ZoneOffset as i32)) as i16);
                    DisplayClass::Cursor_Mark(this, _pos, true)
                });
            }
        }
        (*this).ZoneCell = pos;
        (*this).ProximityCheck = (unsafe {
            let mut _object: *const ObjectTypeClass = (*this).PendingObject;
            DisplayClass::Passes_Proximity_Check(this, _object)
        });
        return (prevpos);
    }
pub unsafe fn Get_Occupy_Dimensions(
        this: *mut Self,
        w: *mut i32,
        h: *mut i32,
        mut list: *const i16,
    ) {
        let mut min_x: i32 = 128;
        let mut max_x: i32 = -128_i32;
        let mut min_y: i32 = 128;
        let mut max_y: i32 = -128_i32;
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        (*w) = 0;
        (*h) = 0;
        if !(!(list).is_null()) {
            'loop_: while (((*list) as i32) != (32767)) {
                x = (((*list) as i32) % (128));
                y = (((*list) as i32) / (128));
                max_x = (if ((max_x) > (x)) { (max_x) } else { (x) });
                min_x = (if ((min_x) < (x)) { (min_x) } else { (x) });
                max_y = (if ((max_y) > (y)) { (max_y) } else { (y) });
                min_y = (if ((min_y) < (y)) { (min_y) } else { (y) });
                list.postfix_inc();
            }
            (*w) = (if ((1) > (((max_x) - (min_x)) + (1))) {
                (1)
            } else {
                (((max_x) - (min_x)) + (1))
            });
            (*h) = (if ((1) > (((max_y) - (min_y)) + (1))) {
                (1)
            } else {
                (((max_y) - (min_y)) + (1))
            });
        }
    }
pub unsafe fn Cursor_Mark(this: *mut Self, mut pos: i16, mut on: bool) {
        let mut ptr: *const i16 = std::ptr::null();
        let mut cellptr: *mut CellClass = std::ptr::null_mut();
        if ((pos as u32) >= (((128) * (128)) as u32)) {
            return;
        }
        ptr = (*this).CursorSize;
        'loop_: while (((*ptr) as i32) != (32767)) {
            let mut cell: i16 = (((pos as i32) + ((*ptr.postfix_inc()) as i32)) as i16);
            if (unsafe { MapClass::In_Radar(this as *mut MapClass, cell) }) {
                cellptr = (&mut (*(unsafe { MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), cell) }))
                    as *mut CellClass);
                (unsafe { CellClass::Redraw_Objects(&raw mut (*cellptr), false) });
                if on {
                    (*cellptr).IsCursorHere = true;
                } else {
                    (*cellptr).IsCursorHere = false;
                }
            }
        }
        if !((*this).PendingObjectPtr).is_null() {
            ptr = (unsafe {
                ObjectClass::Overlap_List(&raw const (*((*this).PendingObjectPtr).cast_const()))
            });
            'loop_: while (((*ptr) as i32) != (32767)) {
                let mut cell: i16 = (((pos as i32) + ((*ptr.postfix_inc()) as i32)) as i16);
                if (unsafe { MapClass::In_Radar(this as *mut MapClass, cell) }) {
                    cellptr =
                        (&mut (*(unsafe { MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), cell) }))
                            as *mut CellClass);
                    (unsafe { CellClass::Redraw_Objects(&raw mut (*cellptr), false) });
                }
            }
        }
    }
pub unsafe fn AI(this: *mut Self, input: *mut KeyNumType, mut x: i32, mut y: i32) {
        if ((*this).IsRubberBand != 0)
            && (((((unsafe { Get_Mouse_X_175() }) < ((*this).TacPixelX))
                || ((unsafe { Get_Mouse_Y_176() }) < ((*this).TacPixelY)))
                || ((unsafe { Get_Mouse_X_175() })
                    >= (((*this).TacPixelX)
                        + (unsafe { Lepton_To_Pixel_45(((*this).TacLeptonWidth as u16)) }))))
                || ((unsafe { Get_Mouse_Y_176() })
                    >= (((*this).TacPixelY)
                        + (unsafe { Lepton_To_Pixel_45(((*this).TacLeptonHeight as u16)) }))))
        {
            (unsafe {
                DisplayClass::Mouse_Left_Release(
                    this,
                    (-1_i32 as i16),
                    (unsafe { Get_Mouse_X_175() }),
                    (unsafe { Get_Mouse_Y_176() }),
                    std::ptr::null_mut(),
                    ActionType_ACTION_NONE,
                    false,
                )
            });
        }
        (unsafe { MapClass::AI(this as *mut MapClass, input, x, y) });
    }
pub unsafe fn Submit(this: *mut Self, mut object: *const ObjectClass, mut layer: LayerType) {
        if !(object).is_null() {
            (unsafe {
                let _sort: bool = ((layer as i32) == (LayerType_LAYER_GROUND as i32));
                LayerClass::Submit(
                    &raw mut (*Layer_117_get_mut())
                        [(layer) as usize],
                    object,
                    _sort,
                )
            });
        }
    }
pub unsafe fn Remove(this: *mut Self, mut object: *const ObjectClass, mut layer: LayerType) {
        if !(object).is_null() {
            (unsafe {
                LayerClass::Delete(
                    &raw mut (*Layer_117_get_mut())
                        [(layer) as usize],
                    (object as *mut ObjectClass),
                )
            });
        }
    }
pub unsafe fn Click_Cell_Calc(this: *mut Self, mut x: i32, mut y: i32) -> i16 {
        x -= (*this).TacPixelX;
        x = ((unsafe { Pixel_To_Lepton_46(x) }) as i32);
        y -= (*this).TacPixelY;
        y = ((unsafe { Pixel_To_Lepton_46(y) }) as i32);
        if (*IgnoreViewConstraints_135_get_mut())
            || (((x) < ((*this).TacLeptonWidth)) && ((y) < ((*this).TacLeptonHeight)))
        {
            let mut tcoord: u32 = (unsafe {
                let _x: u16 = (unsafe {
                    Pixel_To_Lepton_46(
                        (unsafe {
                            Lepton_To_Pixel_45((unsafe { Coord_X_32((*this).TacticalCoord) }))
                        }),
                    )
                });
                let _y: u16 = (unsafe {
                    Pixel_To_Lepton_46(
                        (unsafe {
                            Lepton_To_Pixel_45((unsafe { Coord_Y_33((*this).TacticalCoord) }))
                        }),
                    )
                });
                XY_Coord_31(_x, _y)
            });
            return (unsafe {
                Coord_Cell_34(
                    (unsafe {
                        Coord_Add_36(tcoord, (unsafe { XY_Coord_31((x as u16), (y as u16)) }))
                    }),
                )
            });
        }
        return ((-1_i32) as i16);
    }
pub unsafe fn Read_INI(this: *mut Self, mut buffer: *mut c_char) {
        let mut name: [c_char; 16] = [(0 as c_char); 16];
        let mut len: i32 = 0_i32;
        let mut tbuffer: *mut c_char = std::ptr::null_mut();
        let mut trigsection: *mut c_char = (c"CellTriggers".as_ptr()).cast_mut();
        let mut buf: [c_char; 20] = [(0 as c_char); 20];
        let mut cell: i32 = 0_i32;
        let mut i: i32 = 0_i32;
        (unsafe {
            let _x: i32 = (unsafe {
                WWGetPrivateProfileInt_242(c"MAP".as_ptr(), c"X".as_ptr(), 1, (buffer).cast_const())
            });
            let _y: i32 = (unsafe {
                WWGetPrivateProfileInt_242(c"MAP".as_ptr(), c"Y".as_ptr(), 1, (buffer).cast_const())
            });
            let _w: i32 = (unsafe {
                WWGetPrivateProfileInt_242(
                    c"MAP".as_ptr(),
                    c"Width".as_ptr(),
                    ((128) - (2)),
                    (buffer).cast_const(),
                )
            });
            let _h: i32 = (unsafe {
                WWGetPrivateProfileInt_242(
                    c"MAP".as_ptr(),
                    c"Height".as_ptr(),
                    ((128) - (2)),
                    (buffer).cast_const(),
                )
            });
            MapClass::Set_Map_Dimensions(this as *mut MapClass, _x, _y, _w, _h)
        });
        (unsafe {
            WWGetPrivateProfileString_243(
                c"MAP".as_ptr(),
                c"Theater".as_ptr(),
                (*Theaters_76_get_mut())
                    [(TheaterType_THEATER_DESERT) as usize]
                    .Name
                    .as_ptr(),
                name.as_mut_ptr(),
                13_u32,
                (buffer).cast_const(),
            )
        });
        (*this).Theater = (unsafe { Theater_From_Name_239((name.as_mut_ptr()).cast_const()) });
        if (((*this).Theater as i32) == (TheaterType_THEATER_NONE as i32)) {
            (*this).Theater = TheaterType_THEATER_DESERT;
        }
        if (((*this).Theater as i32)
            != ((*LastTheater_79_get_mut()) as i32))
        {
            (unsafe { Reset_Theater_Shapes_229() });
        }
        (unsafe {
            let _theater: TheaterType = (*this).Theater;
            MapClass::Init(this as *mut MapClass, _theater)
        });
        (unsafe { TerrainTypeClass::Init((*this).Theater) });
        (unsafe { TemplateTypeClass::Init((*this).Theater) });
        (unsafe { OverlayTypeClass::Init((*this).Theater) });
        (unsafe { UnitTypeClass::Init((*this).Theater) });
        (unsafe { InfantryTypeClass::Init((*this).Theater) });
        (unsafe { BuildingTypeClass::Init((*this).Theater) });
        (unsafe { BulletTypeClass::Init((*this).Theater) });
        (unsafe { AnimTypeClass::Init((*this).Theater) });
        (unsafe { AircraftTypeClass::Init((*this).Theater) });
        (unsafe { SmudgeTypeClass::Init((*this).Theater) });
        (*LastTheater_79_get_mut()) = (*this).Theater;
        i = 0;
        'loop_: while ((i) < (*WAYPT_COUNT_27_get_mut())) {
            'for_body: {
                (unsafe { cnc_sprintf(buf.as_mut_ptr(), c"%d".as_ptr(), Box::new([(i).into()])) });
                (*Waypoint_107_get_mut())[(i) as usize] = ((unsafe {
                    WWGetPrivateProfileInt_242(
                        c"Waypoints".as_ptr(),
                        (buf.as_mut_ptr()).cast_const(),
                        -1_i32,
                        (buffer).cast_const(),
                    )
                })
                    as i16);
                if (((*Waypoint_107_get_mut())[(i) as usize]
                    as i32)
                    != (-1_i32))
                {
                    (*(unsafe {
                        MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)),
                            (*Waypoint_107_get_mut())
                                [(i) as usize],
                        )
                    }))
                    .IsWaypoint = true;
                }
            }
            i.postfix_inc();
        }
        if (((*Waypoint_107_get_mut())
            [(*WAYPT_HOME_24_get_mut()) as usize]
            as i32)
            == (-1_i32))
        {
            (*Waypoint_107_get_mut())
                [(*WAYPT_HOME_24_get_mut()) as usize] = (unsafe {
                let _x: i32 = (*this).MapCellX;
                let _y: i32 = (*this).MapCellY;
                XY_Cell_30(_x, _y)
            });
        }
        (unsafe {
            DisplayClass::Set_Tactical_Position(
                this,
                ((((unsafe {
                    Cell_Coord_35(
                        (*Waypoint_107_get_mut())
                            [(*WAYPT_HOME_24_get_mut())
                                as usize],
                    )
                }) as i64)
                    & (4278255360_i64)) as u32),
            )
        });
        (*Views_108_get_mut())[(0) as usize] = {
            (*Views_108_get_mut())[(1) as usize] = {
                (*Views_108_get_mut())[(2) as usize] = {
                    (*Views_108_get_mut())[(3) as usize] =
                        (*Waypoint_107_get_mut())
                            [(*WAYPT_HOME_24_get_mut())
                                as usize];
                    (*Views_108_get_mut())[(3) as usize]
                };
                (*Views_108_get_mut())[(2) as usize]
            };
            (*Views_108_get_mut())[(1) as usize]
        };
        len = (((cnc_strlen((buffer).cast_const())).wrapping_add(2_usize)) as i32);
        tbuffer = buffer.offset((len) as isize);
        (unsafe {
            WWGetPrivateProfileString_243(
                (trigsection).cast_const(),
                std::ptr::null(),
                std::ptr::null(),
                tbuffer,
                (((*ShapeBufferSize_113_get_mut()) - (len))
                    as u32),
                (buffer).cast_const(),
            )
        });
        'loop_: while (((*tbuffer) as i32) != (('\0' as c_char) as i32)) {
            (unsafe {
                let _buffer: *mut c_char = buf.as_mut_ptr();
                let _size: u32 = (((::std::mem::size_of::<[c_char; 20]>() as usize)
                    .wrapping_sub(1_usize)) as u32);
                WWGetPrivateProfileString_243(
                    (trigsection).cast_const(),
                    (tbuffer).cast_const(),
                    std::ptr::null(),
                    _buffer,
                    _size,
                    (buffer).cast_const(),
                )
            });
            cell = (unsafe { cnc_atoi((tbuffer).cast_const()) });
            if (((cell) > (0)) && ((cell) < ((128) * (128))))
                && (!((*(unsafe { MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), (cell as i16)) }))
                    .IsTrigger))
            {
                (*(unsafe {
                    DynamicVectorClass_TriggerClass_ptr_::operator_index_13(
                        &raw mut (*CellTriggers_109_get_mut()),
                        cell,
                    )
                })) = (unsafe { TriggerClass::As_Pointer((buf.as_mut_ptr()).cast_const()) });
                if !(*(unsafe {
                    DynamicVectorClass_TriggerClass_ptr_::operator_index_13(
                        &raw mut (*CellTriggers_109_get_mut()),
                        cell,
                    )
                }))
                .is_null()
                {
                    (*(unsafe { MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), (cell as i16)) }))
                        .IsTrigger = true;
                    if !(*(unsafe {
                        DynamicVectorClass_TriggerClass_ptr_::operator_index_13(
                            &raw mut (*CellTriggers_109_get_mut()),
                            cell,
                        )
                    }))
                    .is_null()
                    {
                        (*(*(unsafe {
                            DynamicVectorClass_TriggerClass_ptr_::operator_index_13(
                                &raw mut (*CellTriggers_109_get_mut()),
                                cell,
                            )
                        })))
                        .AttachCount
                        .postfix_inc();
                    }
                }
            }
            tbuffer =
                (tbuffer).wrapping_add(
                    (cnc_strlen((tbuffer).cast_const())).wrapping_add(1_usize) as usize,
                );
        }
    }
pub unsafe fn Write_INI(this: *mut Self, mut buffer: *mut c_char) {
        let mut entry: [c_char; 20] = [(0 as c_char); 20];
        (unsafe {
            WWWritePrivateProfileString_245(
                c"MAP".as_ptr(),
                c"Theater".as_ptr(),
                (*Theaters_76_get_mut())
                    [((*this).Theater) as usize]
                    .Name
                    .as_ptr(),
                (buffer).cast_const(),
            )
        });
        (unsafe {
            WWWritePrivateProfileInt_244(
                c"MAP".as_ptr(),
                c"X".as_ptr(),
                (*this).MapCellX,
                (buffer).cast_const(),
            )
        });
        (unsafe {
            WWWritePrivateProfileInt_244(
                c"MAP".as_ptr(),
                c"Y".as_ptr(),
                (*this).MapCellY,
                (buffer).cast_const(),
            )
        });
        (unsafe {
            WWWritePrivateProfileInt_244(
                c"MAP".as_ptr(),
                c"Width".as_ptr(),
                (*this).MapCellWidth,
                (buffer).cast_const(),
            )
        });
        (unsafe {
            WWWritePrivateProfileInt_244(
                c"MAP".as_ptr(),
                c"Height".as_ptr(),
                (*this).MapCellHeight,
                (buffer).cast_const(),
            )
        });
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (*WAYPT_COUNT_27_get_mut())) {
                'for_body: {
                    (unsafe {
                        cnc_sprintf(entry.as_mut_ptr(), c"%d".as_ptr(), Box::new([(i).into()]))
                    });
                    (unsafe {
                        WWWritePrivateProfileInt_244(
                            c"Waypoints".as_ptr(),
                            (entry.as_mut_ptr()).cast_const(),
                            ((*Waypoint_107_get_mut())
                                [(i) as usize] as i32),
                            (buffer).cast_const(),
                        )
                    });
                }
                i.postfix_inc();
            }
        }
        (unsafe {
            WWWritePrivateProfileString_245(
                c"CellTriggers".as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                (buffer).cast_const(),
            )
        });
        {
            let mut cell: i16 = 0_i16;
            'loop_: while ((cell as i32) < ((128) * (128))) {
                'for_body: {
                    if (*(unsafe { MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), cell) })).IsTrigger
                    {
                        let mut trig: *const TriggerClass = (*(unsafe {
                            DynamicVectorClass_TriggerClass_ptr_::operator_index_13(
                                &raw mut (*CellTriggers_109_get_mut()),
                                (cell as i32),
                            )
                        }))
                        .cast_const();
                        (unsafe {
                            cnc_sprintf(
                                entry.as_mut_ptr(),
                                c"%d".as_ptr(),
                                Box::new([(cell as i32).into()]),
                            )
                        });
                        (unsafe {
                            WWWritePrivateProfileString_245(
                                c"CellTriggers".as_ptr(),
                                (entry.as_mut_ptr()).cast_const(),
                                (unsafe { TriggerClass::Get_Name(&raw const (*trig)) }),
                                (buffer).cast_const(),
                            )
                        });
                    }
                }
                cell.postfix_inc();
            }
        }
    }
pub unsafe fn Scroll_Map(
        this: *mut Self,
        mut facing: DirType,
        distance: *mut i32,
        mut really: bool,
    ) -> bool {
        if ((*distance) == (0)) {
            return (false);
        }
        let mut crude: FacingType = (unsafe { Dir_Facing_48(facing) });
        if (((unsafe { Coord_X_32((*this).TacticalCoord) }) as i32)
            == ((unsafe { Cell_To_Lepton_43((*this).MapCellX) }) as i32))
            && ((crude as i32) != (FacingType_FACING_W as i32))
        {
            if ((crude as i32) == (FacingType_FACING_SW as i32)) {
                facing = DirType_DIR_S;
            }
            if ((crude as i32) == (FacingType_FACING_NW as i32)) {
                facing = DirType_DIR_N;
            }
        }
        if (((unsafe { Coord_Y_33((*this).TacticalCoord) }) as i32)
            == ((unsafe { Cell_To_Lepton_43((*this).MapCellY) }) as i32))
            && ((crude as i32) != (FacingType_FACING_N as i32))
        {
            if ((crude as i32) == (FacingType_FACING_NW as i32)) {
                facing = DirType_DIR_W;
            }
            if ((crude as i32) == (FacingType_FACING_NE as i32)) {
                facing = DirType_DIR_E;
            }
        }
        if ((((unsafe { Coord_X_32((*this).TacticalCoord) }) as i32) + ((*this).TacLeptonWidth))
            == ((unsafe { Cell_To_Lepton_43((((*this).MapCellX) + ((*this).MapCellWidth))) })
                as i32))
            && ((crude as i32) != (FacingType_FACING_E as i32))
        {
            if ((crude as i32) == (FacingType_FACING_NE as i32)) {
                facing = DirType_DIR_N;
            }
            if ((crude as i32) == (FacingType_FACING_SE as i32)) {
                facing = DirType_DIR_S;
            }
        }
        if ((((unsafe { Coord_Y_33((*this).TacticalCoord) }) as i32) + ((*this).TacLeptonHeight))
            == ((unsafe { Cell_To_Lepton_43((((*this).MapCellY) + ((*this).MapCellHeight))) })
                as i32))
            && ((crude as i32) != (FacingType_FACING_S as i32))
        {
            if ((crude as i32) == (FacingType_FACING_SE as i32)) {
                facing = DirType_DIR_E;
            }
            if ((crude as i32) == (FacingType_FACING_SW as i32)) {
                facing = DirType_DIR_W;
            }
        }
        let mut coord: u32 =
            (unsafe { Coord_Move_173((*this).TacticalCoord, facing, ((*distance) as u16)) });
        let mut xx: i32 = (((unsafe { Coord_X_32(coord) }) as i32)
            - ((unsafe { Cell_To_Lepton_43((*this).MapCellX) }) as i32));
        let mut yy: i32 = (((unsafe { Coord_Y_33(coord) }) as i32)
            - ((unsafe { Cell_To_Lepton_43((*this).MapCellY) }) as i32));
        let mut shifted: bool = ((unsafe {
            let _w: i32 = (*this).TacLeptonWidth;
            let _h: i32 = (*this).TacLeptonHeight;
            let _width: i32 = ((unsafe { Cell_To_Lepton_43((*this).MapCellWidth) }) as i32);
            let _height: i32 = ((unsafe { Cell_To_Lepton_43((*this).MapCellHeight) }) as i32);
            Confine_Rect_168(
                (&mut xx as *mut i32),
                (&mut yy as *mut i32),
                _w,
                _h,
                _width,
                _height,
            )
        }) != 0);
        if ((xx) < (0)) {
            xx = 0;
            shifted = true;
        }
        if ((yy) < (0)) {
            yy = 0;
            shifted = true;
        }
        coord = (unsafe {
            let _x: u16 =
                (((xx) + ((unsafe { Cell_To_Lepton_43((*this).MapCellX) }) as i32)) as u16);
            let _y: u16 =
                (((yy) + ((unsafe { Cell_To_Lepton_43((*this).MapCellY) }) as i32)) as u16);
            XY_Coord_31(_x, _y)
        });
        if shifted {
            (*distance) = (unsafe { Distance_53((*this).TacticalCoord, coord) });
        }
        if (!((*distance) != 0)) || ((coord) == ((*this).TacticalCoord)) {
            return (false);
        }
        if really {
            (unsafe { DisplayClass::Set_Tactical_Position(this, coord) });
            (*this).IsToRedraw = (true as u32);
            (unsafe { MapClass::Flag_To_Redraw(this as *mut MapClass, false) });
        }
        return (true);
    }
pub unsafe fn Refresh_Cells(this: *mut Self, mut cell: i16, mut list: *const i16) {
        if (((*list) as i32) == (32766)) {
            list.postfix_inc();
        }
        'loop_: while (((*list) as i32) != (32767)) {
            let mut newcell: i16 = (((cell as i32) + ((*list.postfix_inc()) as i32)) as i16);
            if (unsafe { MapClass::In_Radar(this as *mut MapClass, newcell) }) {
                (unsafe {
                    CellClass::Redraw_Objects(
                        &raw mut (*(unsafe {
                            MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), newcell)
                        })),
                        false,
                    )
                });
            }
        }
    }
pub unsafe fn Cell_Shadow(this: *mut Self, mut cell: i16, mut house: *mut HouseClass) -> i32 {
        if (house).is_null() {
            return -1_i32;
        }
        let mut index: i32 = 0_i32;
        let mut value: i32 = -1_i32;
        let mut cellptr: *mut CellClass = std::ptr::null_mut();
        if ((((unsafe { Cell_X_28(cell) }) - (1)) as u32) >= (((128) - (2)) as u32)) {
            return (-2_i32);
        }
        if ((((unsafe { Cell_Y_29(cell) }) - (1)) as u32) >= (((128) - (2)) as u32)) {
            return (-2_i32);
        }
        cellptr = (&mut (*(unsafe { MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), cell) }))
            as *mut CellClass);
        if !(unsafe { CellClass::Is_Mapped(&raw const (*(cellptr).cast_const()), house) }) {
            index = 0;
            cellptr.postfix_dec();
            if (unsafe { CellClass::Is_Mapped(&raw const (*(cellptr).cast_const()), house) }) {
                index |= 8;
            }
            cellptr = (cellptr).wrapping_add((((128) + (1)) as i32) as usize);
            if (unsafe { CellClass::Is_Mapped(&raw const (*(cellptr).cast_const()), house) }) {
                index |= 4;
            }
            cellptr = (cellptr).wrapping_sub((((128) - (1)) as i32) as usize);
            if (unsafe { CellClass::Is_Mapped(&raw const (*(cellptr).cast_const()), house) }) {
                index |= 2;
            }
            cellptr = (cellptr).wrapping_sub((((128) + (1)) as i32) as usize);
            if (unsafe { CellClass::Is_Mapped(&raw const (*(cellptr).cast_const()), house) }) {
                index |= 1;
            }
            value = ((*CardShadow_256_get_mut())
                [(index) as usize] as i32);
            if ((value) == (-2_i32)) {
                index = 0;
                cellptr.postfix_dec();
                if (unsafe { CellClass::Is_Mapped(&raw const (*(cellptr).cast_const()), house) }) {
                    index |= 8;
                }
                cellptr = (cellptr).wrapping_add((((128) * (2)) as i32) as usize);
                if (unsafe { CellClass::Is_Mapped(&raw const (*(cellptr).cast_const()), house) }) {
                    index |= 4;
                }
                cellptr = (cellptr).wrapping_add((2 as i32) as usize);
                if (unsafe { CellClass::Is_Mapped(&raw const (*(cellptr).cast_const()), house) }) {
                    index |= 2;
                }
                cellptr = (cellptr).wrapping_sub((((128) * (2)) as i32) as usize);
                if (unsafe { CellClass::Is_Mapped(&raw const (*(cellptr).cast_const()), house) }) {
                    index |= 1;
                }
                value = ((*DiagShadow_257_get_mut())
                    [(index) as usize] as i32);
            }
        }
        return (value);
    }
pub unsafe fn Map_Cell(
        this: *mut Self,
        mut cell: i16,
        mut house: *mut HouseClass,
        mut and_for_allies: bool,
    ) -> bool {
        if ((house).is_null()) || ((cell as i32) >= (((*this).Size as i16) as i32)) {
            return (false);
        }
        if !((*house).IsHuman) {
            if (!(*ShareAllyVisibility_88_get_mut()))
                || (!(and_for_allies))
            {
                return false;
            }
        }
        if (*ShareAllyVisibility_88_get_mut())
            && (and_for_allies)
        {
            let mut first_house: HousesType =
                if (((*GameToPlay_111_get_mut()) as i32)
                    == (GameType_GAME_NORMAL as i32))
                {
                    HousesType_HOUSE_FIRST
                } else {
                    HousesType_HOUSE_MULTI1
                };
            {
                let mut house_type: HousesType = first_house;
                'loop_: while ((house_type as i32) < (HousesType_HOUSE_COUNT as i32)) {
                    'for_body: {
                        let mut hptr: *mut HouseClass =
                            (unsafe { HouseClass::As_Pointer(house_type) });
                        if (!(hptr).is_null()) && ((*hptr).IsActive) {
                            if ((hptr) != (house))
                                && (unsafe {
                                    HouseClass::Is_Ally_5(&raw const (*(house).cast_const()), hptr)
                                })
                            {
                                (unsafe { DisplayClass::Map_Cell(this, cell, hptr, false) });
                            }
                        }
                    }
                    (unsafe {
                        let _ht: *mut HousesType = &mut house_type;
                        operator_post_inc_2(_ht, 0)
                    });
                }
            }
        }
        if (unsafe {
            CellClass::Is_Mapped(
                &raw const (*(unsafe { MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), cell) })),
                house,
            )
        }) {
            return (false);
        }
        (unsafe {
            CellClass::Set_Mapped(
                &raw mut (*(unsafe { MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), cell) })),
                house,
                true,
            )
        });
        (unsafe {
            CellClass::Set_Visible(
                &raw mut (*(unsafe { MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), cell) })),
                house,
                true,
            )
        });
        (unsafe {
            CellClass::Redraw_Objects(
                &raw mut (*(unsafe { MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), cell) })),
                false,
            )
        });
        let mut xx: i32 = (unsafe { Cell_X_28(cell) });
        {
            let mut dir: FacingType = FacingType_FACING_FIRST;
            'loop_: while ((dir as i32) < (FacingType_FACING_COUNT as i32)) {
                'for_body: {
                    let mut shadow: i32 = 0_i32;
                    let mut c: i16 = 0_i16;
                    let mut xdiff: i32 = 0_i32;
                    c = (unsafe { Adjacent_Cell_50(cell, dir) });
                    if ((c as u32) >= (((128) * (128)) as u32)) {
                        break 'for_body;
                    }
                    xdiff = ((unsafe { Cell_X_28(c) }) - (xx));
                    xdiff = (if ((xdiff) < (0)) { -(xdiff) } else { (xdiff) });
                    if ((xdiff) > (1)) {
                        break 'for_body;
                    }
                    if ((c as i32) != (cell as i32))
                        && (!(unsafe {
                            CellClass::Is_Mapped(
                                &raw const (*(unsafe {
                                    MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), c)
                                })),
                                house,
                            )
                        }))
                    {
                        shadow = (unsafe { DisplayClass::Cell_Shadow(this, c, house) });
                        if ((shadow) == (-1_i32)) {
                            (unsafe { DisplayClass::Map_Cell(this, c, house, false) });
                        } else {
                            if ((shadow) != (-2_i32)) {
                                (unsafe {
                                    CellClass::Set_Visible(
                                        &raw mut (*(unsafe {
                                            MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), c)
                                        })),
                                        house,
                                        true,
                                    )
                                });
                                (unsafe {
                                    CellClass::Redraw_Objects(
                                        &raw mut (*(unsafe {
                                            MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), c)
                                        })),
                                        false,
                                    )
                                });
                            }
                        }
                    }
                }
                (unsafe {
                    let _n: *mut FacingType = &mut dir;
                    operator_post_inc_8(_n, 0)
                });
            }
        }
        let mut tech: *mut TechnoClass = (unsafe {
            CellClass::Cell_Techno(
                &raw const (*(unsafe { MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), cell) })),
            )
        });
        if !(tech).is_null() {
            (unsafe { TechnoClass::Revealed(&raw mut (*(tech as *mut TechnoClass)), house) });
        }
        return (true);
    }
pub unsafe fn Coord_To_Pixel(
        this: *mut Self,
        mut coord: u32,
        mut x: *mut i32,
        mut y: *mut i32,
    ) -> bool {
        let mut xtac: i32 = ((unsafe {
            Pixel_To_Lepton_46(
                (unsafe { Lepton_To_Pixel_45((unsafe { Coord_X_32((*this).TacticalCoord) })) }),
            )
        }) as i32);
        let mut xoff: i32 = ((unsafe {
            Pixel_To_Lepton_46((unsafe { Lepton_To_Pixel_45((unsafe { Coord_X_32(coord) })) }))
        }) as i32);
        xoff = (((xoff) + ((256) * (2))) - (xtac));
        let mut ytac: i32 = ((unsafe {
            Pixel_To_Lepton_46(
                (unsafe { Lepton_To_Pixel_45((unsafe { Coord_Y_33((*this).TacticalCoord) })) }),
            )
        }) as i32);
        let mut yoff: i32 = ((unsafe {
            Pixel_To_Lepton_46((unsafe { Lepton_To_Pixel_45((unsafe { Coord_Y_33(coord) })) }))
        }) as i32);
        yoff = (((yoff) + ((256) * (2))) - (ytac));
        (*x) = ((unsafe { Lepton_To_Pixel_45((xoff as u16)) }) - ((24) * (2)));
        (*y) = ((unsafe { Lepton_To_Pixel_45((yoff as u16)) }) - ((24) * (2)));
        return ((coord != 0)
            && ((*IgnoreViewConstraints_135_get_mut())
                || (((xoff) <= (((*this).TacLeptonWidth) + (((256) * (2)) * (2))))
                    && ((yoff) <= (((*this).TacLeptonHeight) + (((256) * (2)) * (2)))))));
    }
pub unsafe fn Push_Onto_TacMap(this: *mut Self, source: *mut u32, dest: *mut u32) -> bool {
        if (!((*source) != 0)) || (!((*dest) != 0)) {
            return (false);
        }
        let mut x1: i32 = ((unsafe { Coord_X_32((*source)) }) as i32);
        let mut y1: i32 = ((unsafe { Coord_Y_33((*source)) }) as i32);
        let mut x2: i32 = ((unsafe { Coord_X_32((*dest)) }) as i32);
        let mut y2: i32 = ((unsafe { Coord_Y_33((*dest)) }) as i32);
        let mut left: i32 = ((unsafe { Coord_X_32((*this).TacticalCoord) }) as i32);
        let mut right: i32 =
            (((unsafe { Coord_X_32((*this).TacticalCoord) }) as i32) + ((*this).TacLeptonWidth));
        let mut top: i32 = ((unsafe { Coord_Y_33((*this).TacticalCoord) }) as i32);
        let mut bottom: i32 =
            (((unsafe { Coord_Y_33((*this).TacticalCoord) }) as i32) + ((*this).TacLeptonHeight));
        if ((x1) < (left)) && ((x2) < (left)) {
            return (false);
        }
        if ((x1) > (right)) && ((x2) > (right)) {
            return (false);
        }
        if ((y1) < (top)) && ((y2) < (top)) {
            return (false);
        }
        if ((y1) > (bottom)) && ((y2) > (bottom)) {
            return (false);
        }
        x1 = (unsafe { Bound_246(x1, left, right) });
        x2 = (unsafe { Bound_246(x2, left, right) });
        y1 = (unsafe { Bound_246(y1, top, bottom) });
        y2 = (unsafe { Bound_246(y2, top, bottom) });
        (*source) = (unsafe { XY_Coord_31((x1 as u16), (y1 as u16)) });
        (*dest) = (unsafe { XY_Coord_31((x2 as u16), (y2 as u16)) });
        return (true);
    }
pub unsafe fn Cell_Object(
        this: *mut Self,
        mut cell: i16,
        mut x: i32,
        mut y: i32,
    ) -> *mut ObjectClass {
        return (unsafe {
            CellClass::Cell_Object(
                &raw const (*(unsafe { MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), cell) })),
                x,
                y,
            )
        });
    }
pub unsafe fn Draw_It(this: *mut Self, mut forced: bool) {
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        (unsafe { MapClass::Draw_It(this as *mut MapClass, forced) });
        if ((*this).IsToRedraw != 0) || (forced) {
            (*this).IsToRedraw = (false as u32);
            (unsafe { DisplayClass::Refresh_Band(this) });
            let mut num: i32 = (unsafe {
                MessageListClass::Num_Messages(
                    &raw const (*Messages_110_get_mut()),
                )
            });
            if (num != 0) {
                let mut cell: i16 = 0_i16;
                cell = (unsafe { Coord_Cell_34((*this).TacticalCoord) });
                'loop_: while ((cell as i32)
                    < ((((unsafe { Coord_Cell_34((*this).TacticalCoord) }) as i32)
                        + (unsafe { Lepton_To_Cell_44(((*this).TacLeptonWidth as u16)) }))
                        + (1)))
                {
                    'for_body: {
                        (unsafe {
                            CellClass::Redraw_Objects(
                                &raw mut (*(unsafe {
                                    MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), cell)
                                })),
                                false,
                            )
                        });
                    }
                    cell.postfix_inc();
                }
                cell =
                    ((((unsafe { Coord_Cell_34((*this).TacticalCoord) }) as i32) + (128)) as i16);
                'loop_: while ((cell as i32)
                    < (((((unsafe { Coord_Cell_34((*this).TacticalCoord) }) as i32) + (128))
                        + (unsafe { Lepton_To_Cell_44(((*this).TacLeptonWidth as u16)) }))
                        + (1)))
                {
                    'for_body: {
                        (unsafe {
                            CellClass::Redraw_Objects(
                                &raw mut (*(unsafe {
                                    MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), cell)
                                })),
                                false,
                            )
                        });
                    }
                    cell.postfix_inc();
                }
                if ((num) > (1)) {
                    cell = ((((unsafe { Coord_Cell_34((*this).TacticalCoord) }) as i32)
                        + ((128) * (2))) as i16);
                    'loop_: while ((cell as i32)
                        < (((((unsafe { Coord_Cell_34((*this).TacticalCoord) }) as i32)
                            + ((128) * (2)))
                            + (unsafe { Lepton_To_Cell_44(((*this).TacLeptonWidth as u16)) }))
                            + (1)))
                    {
                        'for_body: {
                            (unsafe {
                                CellClass::Redraw_Objects(
                                    &raw mut (*(unsafe {
                                        MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), cell)
                                    })),
                                    false,
                                )
                            });
                        }
                        cell.postfix_inc();
                    }
                }
                if ((num) > (3)) {
                    cell = ((((unsafe { Coord_Cell_34((*this).TacticalCoord) }) as i32)
                        + ((128) * (3))) as i16);
                    'loop_: while ((cell as i32)
                        < (((((unsafe { Coord_Cell_34((*this).TacticalCoord) }) as i32)
                            + ((128) * (3)))
                            + (unsafe { Lepton_To_Cell_44(((*this).TacLeptonWidth as u16)) }))
                            + (1)))
                    {
                        'for_body: {
                            (unsafe {
                                CellClass::Redraw_Objects(
                                    &raw mut (*(unsafe {
                                        MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), cell)
                                    })),
                                    false,
                                )
                            });
                        }
                        cell.postfix_inc();
                    }
                }
                if ((num) > (4)) {
                    cell = ((((unsafe { Coord_Cell_34((*this).TacticalCoord) }) as i32)
                        + ((128) * (4))) as i16);
                    'loop_: while ((cell as i32)
                        < (((((unsafe { Coord_Cell_34((*this).TacticalCoord) }) as i32)
                            + ((128) * (4)))
                            + (unsafe { Lepton_To_Cell_44(((*this).TacLeptonWidth as u16)) }))
                            + (1)))
                    {
                        'for_body: {
                            (unsafe {
                                CellClass::Redraw_Objects(
                                    &raw mut (*(unsafe {
                                        MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), cell)
                                    })),
                                    false,
                                )
                            });
                        }
                        cell.postfix_inc();
                    }
                }
            }
            if ((unsafe {
                Lepton_To_Pixel_45((unsafe { Coord_X_32((*this).DesiredTacticalCoord) }))
            }) != (unsafe {
                Lepton_To_Pixel_45((unsafe { Coord_X_32((*this).TacticalCoord) }))
            })) || ((unsafe {
                Lepton_To_Pixel_45((unsafe { Coord_Y_33((*this).DesiredTacticalCoord) }))
            }) != (unsafe {
                Lepton_To_Pixel_45((unsafe { Coord_Y_33((*this).TacticalCoord) }))
            })) {
                let mut xmod: i32 = (unsafe {
                    Lepton_To_Pixel_45((unsafe { Coord_X_32((*this).DesiredTacticalCoord) }))
                });
                let mut ymod: i32 = (unsafe {
                    Lepton_To_Pixel_45((unsafe { Coord_Y_33((*this).DesiredTacticalCoord) }))
                });
                let mut oldx: i32 = ((unsafe {
                    Lepton_To_Pixel_45((unsafe { Coord_X_32((*this).TacticalCoord) }))
                }) - (xmod));
                let mut oldy: i32 = ((unsafe {
                    Lepton_To_Pixel_45((unsafe { Coord_Y_33((*this).TacticalCoord) }))
                }) - (ymod));
                let mut oldw: i32 =
                    ((unsafe { Lepton_To_Pixel_45(((*this).TacLeptonWidth as u16)) })
                        - (if ((oldx) < (0)) { -(oldx) } else { (oldx) }));
                let mut oldh: i32 =
                    ((unsafe { Lepton_To_Pixel_45(((*this).TacLeptonHeight as u16)) })
                        - (if ((oldy) < (0)) { -(oldy) } else { (oldy) }));
                if ((oldw) < (1)) {
                    forced = true;
                }
                if ((oldh) < (1)) {
                    forced = true;
                }
                let mut redraw_right: i32 = if ((oldx) < (0)) { 1 } else { 0 };
                let mut redraw_left: i32 = if ((oldx) > (0)) { 1 } else { 0 };
                let mut redraw_bottom: i32 = if ((oldy) < (0)) { 1 } else { 0 };
                let mut redraw_top: i32 = if ((oldy) > (0)) { 1 } else { 0 };
                (*CachedIconsDrawn_114_get_mut()) = 0;
                (*UnCachedIconsDrawn_115_get_mut()) = 0;
                if (!(forced))
                    && (((oldw)
                        != (unsafe { Lepton_To_Pixel_45(((*this).TacLeptonWidth as u16)) }))
                        || ((oldh)
                            != (unsafe { Lepton_To_Pixel_45(((*this).TacLeptonHeight as u16)) })))
                {
                    (unsafe { DisplayClass::Set_Cursor_Pos(this, (-1_i32 as i16)) });
                    if (unsafe {
                        GraphicBufferClass::Get_IsDirectDraw(
                            &raw const (*HidPage_70_get_mut()),
                        )
                    }) && (!((*OverlappedVideoBlits_116_get_mut()) != 0))
                    {
                        (unsafe { Hide_Mouse_177() });
                        (unsafe {
                            let _sx: i32 =
                                ((if ((oldx) < (0)) { -oldx } else { 0 }) + ((*this).TacPixelX));
                            let _sy: i32 =
                                ((if ((oldy) < (0)) { -oldy } else { 0 }) + ((*this).TacPixelY));
                            let _dx: i32 =
                                ((if ((oldx) < (0)) { 0 } else { oldx }) + ((*this).TacPixelX));
                            let _dy: i32 =
                                ((if ((oldy) < (0)) { 0 } else { oldy }) + ((*this).TacPixelY));
                            GraphicBufferClass::Blit_7(
                                &raw mut (*SeenBuff_69_get_mut()),
                                &mut (*HidPage_70_get_mut()),
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                oldw,
                                oldh,
                            )
                        });
                        (unsafe { Show_Mouse_178() });
                    } else {
                        (unsafe {
                            let _source: *mut GraphicBufferClass =
                                &mut (*HidPage_70_get_mut());
                            let _sx: i32 =
                                ((if ((oldx) < (0)) { -oldx } else { 0 }) + ((*this).TacPixelX));
                            let _sy: i32 =
                                ((if ((oldy) < (0)) { -oldy } else { 0 }) + ((*this).TacPixelY));
                            let _dx: i32 =
                                ((if ((oldx) < (0)) { 0 } else { oldx }) + ((*this).TacPixelX));
                            let _dy: i32 =
                                ((if ((oldy) < (0)) { 0 } else { oldy }) + ((*this).TacPixelY));
                            GraphicBufferClass::Blit_7(
                                &raw mut (*HidPage_70_get_mut()),
                                _source,
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                oldw,
                                oldh,
                            )
                        });
                    }
                } else {
                    forced = true;
                }
                if ((oldx) < (0)) {
                    oldx = 0;
                }
                if ((oldy) < (0)) {
                    oldy = 0;
                }
                (*ScenarioInit_87_get_mut()).postfix_inc();
                (unsafe {
                    let _coord: u32 = (*this).DesiredTacticalCoord;
                    DisplayClass::Set_Tactical_Position(this, _coord)
                });
                (*ScenarioInit_87_get_mut()).postfix_dec();
                if !(forced) {
                    let mut startx: i32 = -(unsafe {
                        Lepton_To_Pixel_45(
                            ((unsafe { Coord_XLepton_41((*this).TacticalCoord) }) as u16),
                        )
                    });
                    let mut starty: i32 = -(unsafe {
                        Lepton_To_Pixel_45(
                            ((unsafe { Coord_YLepton_42((*this).TacticalCoord) }) as u16),
                        )
                    });
                    oldw -= 24;
                    oldh -= 24;
                    if ((oldx.abs()) < (37)) && ((oldy.abs()) < (37)) {
                        let mut extra_x: i32 = if ((oldx.abs()) >= (16)) { 2 } else { 1 };
                        let mut extra_y: i32 = if ((oldy.abs()) >= (16)) { 2 } else { 1 };
                        if (redraw_top != 0) {
                            y = starty;
                            'loop_: while ((y) <= ((starty) + ((24) * (extra_y)))) {
                                'for_body: {
                                    x = startx;
                                    'loop__9: while ((x)
                                        <= ((unsafe {
                                            Lepton_To_Pixel_45(((*this).TacLeptonWidth as u16))
                                        }) + ((24) * (2))))
                                    {
                                        'for_body_7: {
                                            let mut c: i16 = (unsafe {
                                                let _x: i32 = ((unsafe {
                                                    Bound_246(
                                                        x,
                                                        0,
                                                        ((unsafe {
                                                            Lepton_To_Pixel_45(
                                                                ((*this).TacLeptonWidth as u16),
                                                            )
                                                        }) - (1)),
                                                    )
                                                }) + ((*this).TacPixelX));
                                                let _y: i32 = ((unsafe {
                                                    Bound_246(
                                                        y,
                                                        0,
                                                        ((unsafe {
                                                            Lepton_To_Pixel_45(
                                                                ((*this).TacLeptonHeight as u16),
                                                            )
                                                        }) - (1)),
                                                    )
                                                }) + ((*this).TacPixelY));
                                                DisplayClass::Click_Cell_Calc(this, _x, _y)
                                            });
                                            if ((c as i32) > (0)) {
                                                (unsafe {
                                                    CellClass::Redraw_Objects(
                                                        &raw mut (*(unsafe {
                                                            MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)),
                                                                c,
                                                            )
                                                        })),
                                                        true,
                                                    )
                                                });
                                            }
                                        }
                                        x += 24;
                                    }
                                }
                                y += 24;
                            }
                        }
                        if (redraw_bottom != 0) {
                            y = ((unsafe { Lepton_To_Pixel_45(((*this).TacLeptonHeight as u16)) })
                                - ((24) * ((1) + (extra_y))));
                            'loop_: while ((y)
                                <= ((unsafe {
                                    Lepton_To_Pixel_45(((*this).TacLeptonHeight as u16))
                                }) + ((24) * (3))))
                            {
                                'for_body: {
                                    x = startx;
                                    'loop__10: while ((x)
                                        <= ((unsafe {
                                            Lepton_To_Pixel_45(((*this).TacLeptonWidth as u16))
                                        }) + ((24) * (2))))
                                    {
                                        'for_body_8: {
                                            let mut c: i16 = (unsafe {
                                                let _x: i32 = ((unsafe {
                                                    Bound_246(
                                                        x,
                                                        0,
                                                        ((unsafe {
                                                            Lepton_To_Pixel_45(
                                                                ((*this).TacLeptonWidth as u16),
                                                            )
                                                        }) - (1)),
                                                    )
                                                }) + ((*this).TacPixelX));
                                                let _y: i32 = ((unsafe {
                                                    Bound_246(
                                                        y,
                                                        0,
                                                        ((unsafe {
                                                            Lepton_To_Pixel_45(
                                                                ((*this).TacLeptonHeight as u16),
                                                            )
                                                        }) - (1)),
                                                    )
                                                }) + ((*this).TacPixelY));
                                                DisplayClass::Click_Cell_Calc(this, _x, _y)
                                            });
                                            if ((c as i32) > (0)) {
                                                (unsafe {
                                                    CellClass::Redraw_Objects(
                                                        &raw mut (*(unsafe {
                                                            MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)),
                                                                c,
                                                            )
                                                        })),
                                                        true,
                                                    )
                                                });
                                            }
                                        }
                                        x += 24;
                                    }
                                }
                                y += 24;
                            }
                        }
                        if (redraw_left != 0) {
                            x = startx;
                            'loop_: while ((x) <= ((startx) + ((24) * (extra_x)))) {
                                'for_body: {
                                    y = starty;
                                    'loop__11: while ((y)
                                        <= ((unsafe {
                                            Lepton_To_Pixel_45(((*this).TacLeptonHeight as u16))
                                        }) + ((24) * (2))))
                                    {
                                        'for_body_9: {
                                            let mut c: i16 = (unsafe {
                                                let _x: i32 = ((unsafe {
                                                    Bound_246(
                                                        x,
                                                        0,
                                                        ((unsafe {
                                                            Lepton_To_Pixel_45(
                                                                ((*this).TacLeptonWidth as u16),
                                                            )
                                                        }) - (1)),
                                                    )
                                                }) + ((*this).TacPixelX));
                                                let _y: i32 = ((unsafe {
                                                    Bound_246(
                                                        y,
                                                        0,
                                                        ((unsafe {
                                                            Lepton_To_Pixel_45(
                                                                ((*this).TacLeptonHeight as u16),
                                                            )
                                                        }) - (1)),
                                                    )
                                                }) + ((*this).TacPixelY));
                                                DisplayClass::Click_Cell_Calc(this, _x, _y)
                                            });
                                            if ((c as i32) > (0)) {
                                                (unsafe {
                                                    CellClass::Redraw_Objects(
                                                        &raw mut (*(unsafe {
                                                            MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)),
                                                                c,
                                                            )
                                                        })),
                                                        true,
                                                    )
                                                });
                                            }
                                        }
                                        y += 24;
                                    }
                                }
                                x += 24;
                            }
                        }
                        if (redraw_right != 0) {
                            x = ((unsafe { Lepton_To_Pixel_45(((*this).TacLeptonWidth as u16)) })
                                - ((24) * ((extra_x) + (1))));
                            'loop_: while ((x)
                                <= ((unsafe {
                                    Lepton_To_Pixel_45(((*this).TacLeptonWidth as u16))
                                }) + ((24) * (3))))
                            {
                                'for_body: {
                                    y = starty;
                                    'loop__12: while ((y)
                                        <= ((unsafe {
                                            Lepton_To_Pixel_45(((*this).TacLeptonHeight as u16))
                                        }) + ((24) * (2))))
                                    {
                                        'for_body_10: {
                                            let mut c: i16 = (unsafe {
                                                let _x: i32 = ((unsafe {
                                                    Bound_246(
                                                        x,
                                                        0,
                                                        ((unsafe {
                                                            Lepton_To_Pixel_45(
                                                                ((*this).TacLeptonWidth as u16),
                                                            )
                                                        }) - (1)),
                                                    )
                                                }) + ((*this).TacPixelX));
                                                let _y: i32 = ((unsafe {
                                                    Bound_246(
                                                        y,
                                                        0,
                                                        ((unsafe {
                                                            Lepton_To_Pixel_45(
                                                                ((*this).TacLeptonHeight as u16),
                                                            )
                                                        }) - (1)),
                                                    )
                                                }) + ((*this).TacPixelY));
                                                DisplayClass::Click_Cell_Calc(this, _x, _y)
                                            });
                                            if ((c as i32) > (0)) {
                                                (unsafe {
                                                    CellClass::Redraw_Objects(
                                                        &raw mut (*(unsafe {
                                                            MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)),
                                                                c,
                                                            )
                                                        })),
                                                        true,
                                                    )
                                                });
                                            }
                                        }
                                        y += 24;
                                    }
                                }
                                x += 24;
                            }
                        }
                    } else {
                        let mut startx: i32 = -(unsafe {
                            Lepton_To_Pixel_45(
                                ((unsafe { Coord_XLepton_41((*this).TacticalCoord) }) as u16),
                            )
                        });
                        let mut starty: i32 = -(unsafe {
                            Lepton_To_Pixel_45(
                                ((unsafe { Coord_YLepton_42((*this).TacticalCoord) }) as u16),
                            )
                        });
                        oldw -= 24;
                        oldh -= 24;
                        y = starty;
                        'loop_: while ((y)
                            <= ((unsafe { Lepton_To_Pixel_45(((*this).TacLeptonHeight as u16)) })
                                + ((24) * (2))))
                        {
                            'for_body: {
                                x = startx;
                                'loop__13: while ((x)
                                    <= ((unsafe {
                                        Lepton_To_Pixel_45(((*this).TacLeptonWidth as u16))
                                    }) + ((24) * (2))))
                                {
                                    'for_body_11: {
                                        if ((((x) <= (oldx)) || ((x) >= ((oldx) + (oldw))))
                                            || ((y) <= (oldy)))
                                            || ((y) >= ((oldy) + (oldh)))
                                        {
                                            let mut c: i16 = (unsafe {
                                                let _x: i32 = ((unsafe {
                                                    Bound_246(
                                                        x,
                                                        0,
                                                        ((unsafe {
                                                            Lepton_To_Pixel_45(
                                                                ((*this).TacLeptonWidth as u16),
                                                            )
                                                        }) - (1)),
                                                    )
                                                }) + ((*this).TacPixelX));
                                                let _y: i32 = ((unsafe {
                                                    Bound_246(
                                                        y,
                                                        0,
                                                        ((unsafe {
                                                            Lepton_To_Pixel_45(
                                                                ((*this).TacLeptonHeight as u16),
                                                            )
                                                        }) - (1)),
                                                    )
                                                }) + ((*this).TacPixelY));
                                                DisplayClass::Click_Cell_Calc(this, _x, _y)
                                            });
                                            if ((c as i32) > (0)) {
                                                (unsafe {
                                                    CellClass::Redraw_Objects(
                                                        &raw mut (*(unsafe {
                                                            MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)),
                                                                c,
                                                            )
                                                        })),
                                                        true,
                                                    )
                                                });
                                            }
                                        }
                                    }
                                    x += 24;
                                }
                            }
                            y += 24;
                        }
                    }
                }
            } else {
                (*ScenarioInit_87_get_mut()).postfix_inc();
                if (((*this).DesiredTacticalCoord) != ((*this).TacticalCoord)) {
                    (unsafe {
                        let _coord: u32 = (*this).DesiredTacticalCoord;
                        DisplayClass::Set_Tactical_Position(this, _coord)
                    });
                }
                (*ScenarioInit_87_get_mut()).postfix_dec();
            }
            if forced {
                (unsafe {
                    BooleanVectorClass::Set(
                        &raw mut (*CellRedraw_134_get_mut()),
                    )
                });
            }
            (unsafe { DisplayClass::Redraw_Icons(this, 0) });
            if (unsafe {
                GraphicBufferClass::Lock(
                    &raw mut (*HidPage_70_get_mut()),
                )
            }) {
                {
                    let mut layer: LayerType = LayerType_LAYER_GROUND;
                    'loop_: while ((layer as i32) < (LayerType_LAYER_COUNT as i32)) {
                        'for_body: {
                            {
                                let mut index: i32 = 0;
                                'loop__14: while ((index)
                                    < (unsafe {
                                        LayerClass::Count(
                                            &raw const (*Layer_117_get_mut())[(layer) as usize],
                                        )
                                    }))
                                {
                                    'for_body_12: {
                                        (unsafe {
                                            ObjectClass::Render(
                                                &raw mut (*(unsafe {
                                                    LayerClass :: operator_index ( &raw const (*Layer_117_get_mut()) [ ( layer ) as usize ] , index , )
                                                })),
                                                forced,
                                            )
                                        });
                                    }
                                    index.postfix_inc();
                                }
                            }
                        }
                        (unsafe {
                            let _n: *mut LayerType = &mut layer;
                            operator_post_inc_4(_n, 0)
                        });
                    }
                }
                (unsafe { DisplayClass::Redraw_Shadow(this) });
            }
            (unsafe { DisplayClass::Redraw_Shadow_Rects(this) });
            (unsafe {
                GraphicBufferClass::Unlock(
                    &raw mut (*HidPage_70_get_mut()),
                )
            });
            if ((*this).IsRubberBand != 0) {
                (unsafe {
                    let _x1: i32 = (((*this).BandX) + ((*this).TacPixelX));
                    let _y1: i32 = (((*this).BandY) + ((*this).TacPixelY));
                    let _x2: i32 = (((*this).NewX) + ((*this).TacPixelX));
                    let _y2: i32 = (((*this).NewY) + ((*this).TacPixelY));
                    GraphicBufferClass::Draw_Rect(
                        &raw mut (*(*LogicPage_72_get_mut())),
                        _x1,
                        _y1,
                        _x2,
                        _y2,
                        (ColorType_WHITE as i32),
                    )
                });
            }
            (unsafe {
                BooleanVectorClass::Reset(
                    &raw mut (*CellRedraw_134_get_mut()),
                )
            });
        }
    }
pub unsafe fn Redraw_Icons(this: *mut Self, mut draw_flags: i32) {
        (*this).IsShadowPresent = (false as u32);
        {
            let mut y: i32 = -(unsafe { Coord_YLepton_42((*this).TacticalCoord) });
            'loop_: while ((y) <= ((*this).TacLeptonHeight)) {
                'for_body: {
                    {
                        let mut x: i32 = -(unsafe { Coord_XLepton_41((*this).TacticalCoord) });
                        'loop__15: while ((x) <= ((*this).TacLeptonWidth)) {
                            'for_body_13: {
                                let mut coord: u32 = (unsafe {
                                    Coord_Add_36(
                                        (*this).TacticalCoord,
                                        (unsafe { XY_Coord_31((x as u16), (y as u16)) }),
                                    )
                                });
                                let mut cell: i16 = (unsafe { Coord_Cell_34(coord) });
                                coord = ((((unsafe { Cell_Coord_35(cell) }) as i64)
                                    & (4278255360_i64))
                                    as u32);
                                if (unsafe { DisplayClass::In_View(this, cell) })
                                    && (unsafe {
                                        DisplayClass::Is_Cell_Flagged((this).cast_const(), cell)
                                    })
                                {
                                    let mut xpixel: i32 = 0_i32;
                                    let mut ypixel: i32 = 0_i32;
                                    if (unsafe {
                                        DisplayClass::Coord_To_Pixel(
                                            this,
                                            coord,
                                            &mut xpixel,
                                            &mut ypixel,
                                        )
                                    }) {
                                        let mut cellptr: *mut CellClass = (&mut (*(unsafe {
                                            MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)),
                                                (unsafe { Coord_Cell_34(coord) }),
                                            )
                                        }))
                                            as *mut CellClass);
                                        if (unsafe {
                                            CellClass::Is_Visible(
                                                &raw const (*(cellptr).cast_const()),
                                                (*PlayerPtr_57_get_mut()),
                                            )
                                        }) || (*Debug_Unshroud_85_get_mut()) {
                                            (unsafe {
                                                CellClass::Draw_It_19(
                                                    &raw mut (*cellptr),
                                                    xpixel,
                                                    ypixel,
                                                    (draw_flags != 0),
                                                )
                                            });
                                        }
                                        if (!(unsafe {
                                            CellClass::Is_Mapped(
                                                &raw const (*(cellptr).cast_const()),
                                                (*PlayerPtr_57_get_mut()),
                                            )
                                        })) && (!(*Debug_Unshroud_85_get_mut())) {
                                            (*this).IsShadowPresent = (true as u32);
                                        }
                                    }
                                }
                            }
                            x += 256;
                        }
                    }
                }
                y += 256;
            }
        }
    }
pub unsafe fn Redraw_Shadow(this: *mut Self) {
        if ((*this).IsShadowPresent != 0) {
            {
                let mut y: i32 = -(unsafe { Coord_YLepton_42((*this).TacticalCoord) });
                'loop_: while ((y) <= ((*this).TacLeptonHeight)) {
                    'for_body: {
                        {
                            let mut x: i32 = -(unsafe { Coord_XLepton_41((*this).TacticalCoord) });
                            'loop__16: while ((x) <= ((*this).TacLeptonWidth)) {
                                'for_body_14: {
                                    let mut coord: u32 = (unsafe {
                                        Coord_Add_36(
                                            (*this).TacticalCoord,
                                            (unsafe { XY_Coord_31((x as u16), (y as u16)) }),
                                        )
                                    });
                                    let mut cell: i16 = (unsafe { Coord_Cell_34(coord) });
                                    coord = ((unsafe { Cell_Coord_35(cell) }) & (4278255360_u32));
                                    if (unsafe { DisplayClass::In_View(this, cell) })
                                        && (unsafe {
                                            DisplayClass::Is_Cell_Flagged((this).cast_const(), cell)
                                        })
                                    {
                                        let mut xpixel: i32 = 0_i32;
                                        let mut ypixel: i32 = 0_i32;
                                        if (unsafe {
                                            DisplayClass::Coord_To_Pixel(
                                                this,
                                                coord,
                                                &mut xpixel,
                                                &mut ypixel,
                                            )
                                        }) {
                                            let mut cellptr: *mut CellClass = (&mut (*(unsafe {
                                                MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)),
                                                    (unsafe { Coord_Cell_34(coord) }),
                                                )
                                            }))
                                                as *mut CellClass);
                                            if !(unsafe {
                                                CellClass::Is_Mapped(
                                                    &raw const (*(cellptr).cast_const()),
                                                    (*PlayerPtr_57_get_mut()),
                                                )
                                            }) {
                                                if (unsafe {
                                                    CellClass::Is_Visible(
                                                        &raw const (*(cellptr).cast_const()),
                                                        (*PlayerPtr_57_get_mut()),
                                                    )
                                                }) {
                                                    let mut shadow: i32 = (unsafe {
                                                        DisplayClass::Cell_Shadow(
                                                            this,
                                                            cell,
                                                            (*PlayerPtr_57_get_mut()),
                                                        )
                                                    });
                                                    if ((shadow) >= (0)) {
                                                        (unsafe {
                                                            CC_Draw_Shape_187(
                                                                (*ShadowShapes_132_get_mut()),
                                                                shadow,
                                                                xpixel,
                                                                ypixel,
                                                                WindowNumberType_WINDOW_TACTICAL,
                                                                (*SHAPE_GHOST_22_get_mut()),
                                                                std::ptr::null(),
                                                                ((*ShadowTrans_133_get_mut())
                                                                .as_mut_ptr()
                                                                    as *const c_void),
                                                            )
                                                        });
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                x += 256;
                            }
                        }
                    }
                    y += 256;
                }
            }
        }
    }
pub unsafe fn Redraw_Shadow_Rects(this: *mut Self) {
        if ((*this).IsShadowPresent != 0) {
            {
                let mut y: i32 = -(unsafe { Coord_YLepton_42((*this).TacticalCoord) });
                'loop_: while ((y) <= ((*this).TacLeptonHeight)) {
                    'for_body: {
                        {
                            let mut x: i32 = -(unsafe { Coord_XLepton_41((*this).TacticalCoord) });
                            'loop__17: while ((x) <= ((*this).TacLeptonWidth)) {
                                'for_body_15: {
                                    let mut coord: u32 = (unsafe {
                                        Coord_Add_36(
                                            (*this).TacticalCoord,
                                            (unsafe { XY_Coord_31((x as u16), (y as u16)) }),
                                        )
                                    });
                                    let mut cell: i16 = (unsafe { Coord_Cell_34(coord) });
                                    coord = ((unsafe { Cell_Coord_35(cell) }) & (4278255360_u32));
                                    if (unsafe { DisplayClass::In_View(this, cell) })
                                        && (unsafe {
                                            DisplayClass::Is_Cell_Flagged((this).cast_const(), cell)
                                        })
                                    {
                                        let mut xpixel: i32 = 0_i32;
                                        let mut ypixel: i32 = 0_i32;
                                        if (unsafe {
                                            DisplayClass::Coord_To_Pixel(
                                                this,
                                                coord,
                                                &mut xpixel,
                                                &mut ypixel,
                                            )
                                        }) {
                                            let mut cellptr: *mut CellClass = (&mut (*(unsafe {
                                                MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)),
                                                    (unsafe { Coord_Cell_34(coord) }),
                                                )
                                            }))
                                                as *mut CellClass);
                                            if !(unsafe {
                                                CellClass::Is_Mapped(
                                                    &raw const (*(cellptr).cast_const()),
                                                    (*PlayerPtr_57_get_mut()),
                                                )
                                            }) {
                                                if !(unsafe {
                                                    CellClass::Is_Visible(
                                                        &raw const (*(cellptr).cast_const()),
                                                        (*PlayerPtr_57_get_mut()),
                                                    )
                                                }) {
                                                    let mut ww: i32 = 24;
                                                    let mut hh: i32 = 24;
                                                    if ((unsafe {
                                                        let _width: i32 = (unsafe {
                                                            Lepton_To_Pixel_45(
                                                                ((*this).TacLeptonWidth as u16),
                                                            )
                                                        });
                                                        let _height: i32 = (unsafe {
                                                            Lepton_To_Pixel_45(
                                                                ((*this).TacLeptonHeight as u16),
                                                            )
                                                        });
                                                        Clip_Rect_169(
                                                            (&mut xpixel as *mut i32),
                                                            (&mut ypixel as *mut i32),
                                                            (&mut ww as *mut i32),
                                                            (&mut hh as *mut i32),
                                                            _width,
                                                            _height,
                                                        )
                                                    }) >= (0))
                                                    {
                                                        (unsafe {
                                                            let _x1: i32 =
                                                                (((*this).TacPixelX) + (xpixel));
                                                            let _y1: i32 =
                                                                (((*this).TacPixelY) + (ypixel));
                                                            let _x2: i32 = (((((*this)
                                                                .TacPixelX)
                                                                + (xpixel))
                                                                + (ww))
                                                                - (1));
                                                            let _y2: i32 = (((((*this)
                                                                .TacPixelY)
                                                                + (ypixel))
                                                                + (hh))
                                                                - (1));
                                                            GraphicBufferClass :: Fill_Rect ( &raw mut ( * (*LogicPage_72_get_mut()) ) , _x1 , _y1 , _x2 , _y2 , ( ColorType_BLACK as i32 ) , )
                                                        });
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                x += 256;
                            }
                        }
                    }
                    y += 256;
                }
            }
        }
    }
pub unsafe fn Next_Object(this: *mut Self, mut object: *mut ObjectClass) -> *mut ObjectClass {
        let mut firstobj: *mut ObjectClass = std::ptr::null_mut();
        let mut foundmatch: bool = false;
        if !(!(object).is_null()) {
            foundmatch = true;
        }
        {
            let mut uindex: u32 = 0_u32;
            'loop_: while ((uindex)
                < ((unsafe {
                    LayerClass::Count(
                        &raw const (*Layer_117_get_mut())
                            [(LayerType_LAYER_GROUND) as usize],
                    )
                }) as u32))
            {
                'for_body: {
                    let mut obj: *mut ObjectClass = (unsafe {
                        LayerClass::operator_index(
                            &raw const (*Layer_117_get_mut())
                                [(LayerType_LAYER_GROUND) as usize],
                            (uindex as i32),
                        )
                    });
                    if ((((!(obj).is_null())
                        && (unsafe { ObjectClass::Is_Techno(&raw const (*(obj).cast_const())) }))
                        && (unsafe {
                            TechnoClass::Is_Discovered_By_Player(
                                &raw const (*(obj as *mut TechnoClass).cast_const()),
                                std::ptr::null_mut(),
                            )
                        }))
                        && ((*(unsafe {
                            ObjectClass::Class_Of(&raw const (*(obj).cast_const()))
                        }))
                        .IsSelectable))
                        && (((unsafe { ObjectClass::Owner(&raw const (*(obj).cast_const())) })
                            as i32)
                            == ((*(*(*PlayerPtr_57_get_mut()))
                                .Class)
                                .House as i32))
                    {
                        if !(!(firstobj).is_null()) {
                            firstobj = obj;
                        }
                        if foundmatch {
                            return (obj);
                        }
                        if ((object) == (obj)) {
                            foundmatch = true;
                        }
                    }
                }
                uindex.postfix_inc();
            }
        }
        return (firstobj);
    }
pub unsafe fn Prev_Object(this: *mut Self, mut object: *mut ObjectClass) -> *mut ObjectClass {
        let mut firstobj: *mut ObjectClass = std::ptr::null_mut();
        let mut foundmatch: bool = false;
        if !(!(object).is_null()) {
            foundmatch = true;
        }
        {
            let mut uindex: i32 = ((unsafe {
                LayerClass::Count(
                    &raw const (*Layer_117_get_mut())
                        [(LayerType_LAYER_GROUND) as usize],
                )
            }) - (1));
            'loop_: while ((uindex) >= (0)) {
                'for_body: {
                    let mut obj: *mut ObjectClass = (unsafe {
                        LayerClass::operator_index(
                            &raw const (*Layer_117_get_mut())
                                [(LayerType_LAYER_GROUND) as usize],
                            uindex,
                        )
                    });
                    if ((((!(obj).is_null())
                        && (unsafe { ObjectClass::Is_Techno(&raw const (*(obj).cast_const())) }))
                        && (unsafe {
                            TechnoClass::Is_Discovered_By_Player(
                                &raw const (*(obj as *mut TechnoClass).cast_const()),
                                std::ptr::null_mut(),
                            )
                        }))
                        && ((*(unsafe {
                            ObjectClass::Class_Of(&raw const (*(obj).cast_const()))
                        }))
                        .IsSelectable))
                        && (((unsafe { ObjectClass::Owner(&raw const (*(obj).cast_const())) })
                            as i32)
                            == ((*(*(*PlayerPtr_57_get_mut()))
                                .Class)
                                .House as i32))
                    {
                        if !(!(firstobj).is_null()) {
                            firstobj = obj;
                        }
                        if foundmatch {
                            return (obj);
                        }
                        if ((object) == (obj)) {
                            foundmatch = true;
                        }
                    }
                }
                uindex.postfix_dec();
            }
        }
        return (firstobj);
    }
pub unsafe fn Pixel_To_Coord(this: *mut Self, mut x: i32, mut y: i32) -> u32 {
        x -= (*this).TacPixelX;
        x = ((unsafe { Pixel_To_Lepton_46(x) }) as i32);
        y -= (*this).TacPixelY;
        y = ((unsafe { Pixel_To_Lepton_46(y) }) as i32);
        if (*IgnoreViewConstraints_135_get_mut())
            || (((x) < ((*this).TacLeptonWidth)) && ((y) < ((*this).TacLeptonHeight)))
        {
            return (unsafe {
                Coord_Add_36(
                    (*this).TacticalCoord,
                    (unsafe { XY_Coord_31((x as u16), (y as u16)) }),
                )
            });
        }
        return ((0) as u32);
    }
pub unsafe fn Calculated_Cell(
        this: *mut Self,
        mut dir: SourceType,
        mut house: HousesType,
    ) -> i16 {
        let mut cell: i16 = 0_i16;
        'loop_: while ((cell as i32) == (0)) {
            let mut x: i32 = 0_i32;
            let mut y: i32 = 0_i32;
            let mut index: i32 = 0_i32;
            'switch: {
                match { (dir as i32) } {
                    __v if __v == (SourceType_SOURCE_SHIPPING as i32) => {
                        y = 0;
                        'loop__18: while ((y) < ((*this).MapCellHeight)) {
                            'for_body: {
                                x = 0;
                                'loop__19: while ((x) < ((*this).MapCellWidth)) {
                                    'for_body_16: {
                                        if (((unsafe {
                                            CellClass::Land_Type(
                                                &raw const (*(unsafe {
                                                    let _cell: i16 = (unsafe {
                                                        let _x: i32 = (((*this).MapCellX) + (x));
                                                        let _y: i32 = (((*this).MapCellY) + (y));
                                                        XY_Cell_30(_x, _y)
                                                    });
                                                    MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)),
                                                        _cell,
                                                    )
                                                })),
                                            )
                                        }) as i32)
                                            != (LandType_LAND_WATER as i32))
                                        {
                                            break 'loop__19;
                                        }
                                    }
                                    x.postfix_inc();
                                }
                                if ((x) == ((*this).MapCellWidth)) {
                                    return (unsafe {
                                        let _x: i32 = (((*this).MapCellX) + ((*this).MapCellWidth));
                                        let _y: i32 = (((*this).MapCellY) + (y));
                                        XY_Cell_30(_x, _y)
                                    });
                                }
                            }
                            y.postfix_inc();
                        }
                        return ((0) as i16);
                    }
                    __v if __v == (SourceType_SOURCE_NORTH as i32) => {
                        index = (unsafe { Random_Pick_165(1, (*this).MapCellWidth) });
                        x = 0;
                        'loop__20: while ((x) < ((*this).MapCellWidth)) {
                            'for_body: {
                                cell = (unsafe {
                                    let _x: i32 = (((*this).MapCellX)
                                        + (((x) + (index)) % ((*this).MapCellWidth)));
                                    let _y: i32 = (((*this).MapCellY) - (1));
                                    XY_Cell_30(_x, _y)
                                });
                                if (unsafe {
                                    CellClass::Is_Generally_Clear(
                                        &raw const (*(unsafe {
                                            MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), cell)
                                        })),
                                    )
                                }) && (unsafe {
                                    CellClass::Is_Generally_Clear(
                                        &raw const (*(unsafe {
                                            MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)),
                                                (((cell as i32) + (128)) as i16),
                                            )
                                        })),
                                    )
                                }) {
                                    break 'loop__20;
                                }
                            }
                            x.postfix_inc();
                        }
                        if ((x) == ((*this).MapCellWidth)) {
                            return ((0) as i16);
                        }
                        break 'switch;
                    }
                    __v if __v == (SourceType_SOURCE_EAST as i32) => {
                        index = (unsafe { Random_Pick_165(1, (*this).MapCellHeight) });
                        y = 0;
                        'loop__21: while ((y) < ((*this).MapCellHeight)) {
                            'for_body: {
                                cell = (unsafe {
                                    let _x: i32 = (((*this).MapCellX) + ((*this).MapCellWidth));
                                    let _y: i32 = (((*this).MapCellY)
                                        + (((y) + (index)) % ((*this).MapCellHeight)));
                                    XY_Cell_30(_x, _y)
                                });
                                if (unsafe {
                                    CellClass::Is_Generally_Clear(
                                        &raw const (*(unsafe {
                                            MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), cell)
                                        })),
                                    )
                                }) && (unsafe {
                                    CellClass::Is_Generally_Clear(
                                        &raw const (*(unsafe {
                                            MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)),
                                                (((cell as i32) - (1)) as i16),
                                            )
                                        })),
                                    )
                                }) {
                                    break 'loop__21;
                                }
                            }
                            y.postfix_inc();
                        }
                        if ((y) == ((*this).MapCellHeight)) {
                            return ((0) as i16);
                        }
                        break 'switch;
                    }
                    __v if __v == (SourceType_SOURCE_SOUTH as i32) => {
                        index = (unsafe { Random_Pick_165(1, (*this).MapCellWidth) });
                        x = 0;
                        'loop__22: while ((x) < ((*this).MapCellWidth)) {
                            'for_body: {
                                cell = (unsafe {
                                    let _x: i32 = (((*this).MapCellX)
                                        + (((x) + (index)) % ((*this).MapCellWidth)));
                                    let _y: i32 = (((*this).MapCellY) + ((*this).MapCellHeight));
                                    XY_Cell_30(_x, _y)
                                });
                                if (unsafe {
                                    CellClass::Is_Generally_Clear(
                                        &raw const (*(unsafe {
                                            MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), cell)
                                        })),
                                    )
                                }) && (unsafe {
                                    CellClass::Is_Generally_Clear(
                                        &raw const (*(unsafe {
                                            MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)),
                                                (((cell as i32) - (128)) as i16),
                                            )
                                        })),
                                    )
                                }) {
                                    break 'loop__22;
                                }
                            }
                            x.postfix_inc();
                        }
                        if ((x) == ((*this).MapCellWidth)) {
                            return ((0) as i16);
                        }
                        break 'switch;
                    }
                    __v if __v == (SourceType_SOURCE_WEST as i32) => {
                        index = (unsafe { Random_Pick_165(1, (*this).MapCellHeight) });
                        y = 0;
                        'loop__23: while ((y) < ((*this).MapCellHeight)) {
                            'for_body: {
                                cell = (unsafe {
                                    let _x: i32 = (((*this).MapCellX) - (1));
                                    let _y: i32 = (((*this).MapCellY)
                                        + (((y) + (index)) % ((*this).MapCellHeight)));
                                    XY_Cell_30(_x, _y)
                                });
                                if (unsafe {
                                    CellClass::Is_Generally_Clear(
                                        &raw const (*(unsafe {
                                            MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), cell)
                                        })),
                                    )
                                }) && (unsafe {
                                    CellClass::Is_Generally_Clear(
                                        &raw const (*(unsafe {
                                            MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)),
                                                (((cell as i32) + (1)) as i16),
                                            )
                                        })),
                                    )
                                }) {
                                    break 'loop__23;
                                }
                            }
                            y.postfix_inc();
                        }
                        if ((y) == ((*this).MapCellHeight)) {
                            return ((0) as i16);
                        }
                        break 'switch;
                    }
                    __v if __v == (SourceType_SOURCE_AIR as i32) => {
                        cell = (*Waypoint_107_get_mut())
                            [(*WAYPT_REINF_25_get_mut())
                                as usize];
                        if ((cell as i32) < (1)) {
                            cell = (unsafe { Coord_Cell_34((*this).TacticalCoord) });
                            return (cell);
                        } else {
                            if !(unsafe {
                                CellClass::Cell_Techno(
                                    &raw const (*(unsafe {
                                        MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), cell)
                                    })),
                                )
                            })
                            .is_null()
                            {
                                {
                                    let mut radius: i32 = 1;
                                    'loop__24: while ((radius) < (7)) {
                                        'for_body: {
                                            let mut newcell: i16 = (unsafe {
                                                Coord_Cell_34(
                                                    (unsafe {
                                                        Coord_Scatter_241(
                                                            (unsafe { Cell_Coord_35(cell) }),
                                                            ((radius) << (8)),
                                                            true,
                                                        )
                                                    }),
                                                )
                                            });
                                            if (unsafe { MapClass::In_Radar(this as *mut MapClass, newcell) })
                                                && (!(!(unsafe {
                                                    CellClass::Cell_Techno(
                                                        &raw const (*(unsafe {
                                                            MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)),
                                                                newcell,
                                                            )
                                                        })),
                                                    )
                                                })
                                                .is_null()))
                                            {
                                                cell = newcell;
                                                break 'loop__24;
                                            }
                                        }
                                        radius.postfix_inc();
                                    }
                                }
                            }
                        }
                        break 'switch;
                    }
                    __v if __v == (SourceType_SOURCE_VISIBLE as i32) => {
                        cell = (unsafe {
                            let _x: i32 = ((unsafe { Coord_XCell_39((*this).TacticalCoord) })
                                + (unsafe {
                                    Random_Pick_165(
                                        0,
                                        ((unsafe {
                                            Lepton_To_Cell_44(((*this).TacLeptonWidth as u16))
                                        }) - (1)),
                                    )
                                }));
                            let _y: i32 = ((unsafe { Coord_YCell_40((*this).TacticalCoord) })
                                + (unsafe {
                                    Random_Pick_165(
                                        0,
                                        ((unsafe {
                                            Lepton_To_Cell_44(((*this).TacLeptonHeight as u16))
                                        }) - (1)),
                                    )
                                }));
                            XY_Cell_30(_x, _y)
                        });
                        if ((house as i32)
                            == ((*(*(*PlayerPtr_57_get_mut()))
                                .Class)
                                .House as i32))
                            && (!(unsafe { MapClass::In_Radar(this as *mut MapClass, cell) }))
                        {
                            cell = 0_i16;
                        }
                        break 'switch;
                    }
                    __v if __v == (SourceType_SOURCE_ENEMYBASE as i32)
                        || __v == (SourceType_SOURCE_HOMEBASE as i32) =>
                    {
                        return ((0) as i16);
                    }
                    __v if __v == (SourceType_SOURCE_BEACH as i32) => {
                        let mut cells: [i16; 128] = [0_i16; 128];
                        let mut alternate: [i16; 128] = [0_i16; 128];
                        let mut counter: u32 = 0_u32;
                        x = 0;
                        'loop__25: while ((x) < ((*this).MapCellWidth)) {
                            'for_body: {
                                let mut newcell: i16 = 0_i16;
                                if (((unsafe {
                                    CellClass::Land_Type(
                                        &raw const (*(unsafe {
                                            let _cell: i16 = (unsafe {
                                                let _x: i32 = ((x) + ((*this).MapCellX));
                                                let _y: i32 =
                                                    (((*this).MapCellHeight) + ((*this).MapCellY));
                                                XY_Cell_30(_x, _y)
                                            });
                                            MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), _cell)
                                        })),
                                    )
                                }) as i32)
                                    != (LandType_LAND_WATER as i32))
                                {
                                    break 'for_body;
                                }
                                if (((unsafe {
                                    CellClass::Land_Type(
                                        &raw const (*(unsafe {
                                            let _cell: i16 = (unsafe {
                                                let _x: i32 = ((x) + ((*this).MapCellX));
                                                let _y: i32 = ((((*this).MapCellHeight)
                                                    + ((*this).MapCellY))
                                                    - (1));
                                                XY_Cell_30(_x, _y)
                                            });
                                            MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), _cell)
                                        })),
                                    )
                                }) as i32)
                                    != (LandType_LAND_WATER as i32))
                                {
                                    break 'for_body;
                                }
                                y = (*this).MapCellHeight;
                                'loop__26: while ((y) >= (0)) {
                                    'for_body_17: {
                                        newcell = (unsafe {
                                            let _x: i32 = ((x) + ((*this).MapCellX));
                                            let _y: i32 = ((y) + ((*this).MapCellY));
                                            XY_Cell_30(_x, _y)
                                        });
                                        if !(unsafe {
                                            CellClass::Cell_Techno(
                                                &raw const (*(unsafe {
                                                    MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)),
                                                        newcell,
                                                    )
                                                })),
                                            )
                                        })
                                        .is_null()
                                        {
                                            break 'loop__26;
                                        }
                                        if (((unsafe {
                                            CellClass::Land_Type(
                                                &raw const (*(unsafe {
                                                    MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)),
                                                        newcell,
                                                    )
                                                })),
                                            )
                                        }) as i32)
                                            != (LandType_LAND_WATER as i32))
                                        {
                                            break 'loop__26;
                                        }
                                    }
                                    y.postfix_dec();
                                }
                                let mut land: LandType = (unsafe {
                                    CellClass::Land_Type(
                                        &raw const (*(unsafe {
                                            MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), newcell)
                                        })),
                                    )
                                });
                                if (((((((((land as i32) == (LandType_LAND_BEACH as i32))
                                    || ((land as i32) == (LandType_LAND_CLEAR as i32)))
                                    || ((land as i32) == (LandType_LAND_ROAD as i32)))
                                    && (!(!(unsafe {
                                        CellClass::Cell_Techno(
                                            &raw const (*(unsafe {
                                                MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)),
                                                    newcell,
                                                )
                                            })),
                                        )
                                    })
                                    .is_null())))
                                    && (!((unsafe {
                                        CellClass::Cell_Terrain(
                                            &raw const (*(unsafe {
                                                MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)),
                                                    newcell,
                                                )
                                            })),
                                        )
                                    }) != 0)))
                                    && (!(!(unsafe {
                                        CellClass::Cell_Techno(
                                            &raw const (*(unsafe {
                                                MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)),
                                                    (((newcell as i32) - (128)) as i16),
                                                )
                                            })),
                                        )
                                    })
                                    .is_null())))
                                    && (!((unsafe {
                                        CellClass::Cell_Terrain(
                                            &raw const (*(unsafe {
                                                MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)),
                                                    (((newcell as i32) - (128)) as i16),
                                                )
                                            })),
                                        )
                                    }) != 0)))
                                    && (!((unsafe {
                                        CellClass::Cell_Terrain(
                                            &raw const (*(unsafe {
                                                MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)),
                                                    (((newcell as i32) - ((128) * (2))) as i16),
                                                )
                                            })),
                                        )
                                    }) != 0)))
                                    && (!(!(unsafe {
                                        CellClass::Cell_Techno(
                                            &raw const (*(unsafe {
                                                MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)),
                                                    (((newcell as i32) - ((128) * (2))) as i16),
                                                )
                                            })),
                                        )
                                    })
                                    .is_null()))
                                {
                                    cells[(counter.postfix_inc()) as usize] = newcell;
                                    if ((counter as usize)
                                        >= ((::std::mem::size_of::<[i16; 128]>() as usize)
                                            .wrapping_div((::std::mem::size_of::<i16>() as usize))))
                                    {
                                        break 'loop__25;
                                    }
                                }
                            }
                            x.postfix_inc();
                        }
                        let mut counter2: i32 = 0;
                        {
                            let mut index: i32 = 1;
                            'loop__27: while ((index) < ((counter as i32) - (1))) {
                                'for_body: {
                                    if (((unsafe { Cell_X_28(cells[((index) - (1)) as usize]) })
                                        + (1))
                                        == (unsafe { Cell_X_28(cells[(index) as usize]) }))
                                        && (((unsafe {
                                            Cell_X_28(cells[((index) + (1)) as usize])
                                        }) - (1))
                                            == (unsafe { Cell_X_28(cells[(index) as usize]) }))
                                    {
                                        alternate[(counter2.postfix_inc()) as usize] =
                                            cells[(index) as usize];
                                    }
                                }
                                index.postfix_inc();
                            }
                        }
                        let mut cell: i16 = 0_i16;
                        if (counter2 != 0) {
                            if ((counter2) < (4)) {
                                cell = alternate[((counter2) - (1)) as usize];
                            } else {
                                cell = alternate[((counter2) - ((counter2) / (4))) as usize];
                            }
                        } else {
                            if (counter != 0) {
                                if ((counter) < (4_u32)) {
                                    cell = cells[((counter).wrapping_sub(1_u32)) as usize];
                                } else {
                                    cell = cells[((counter)
                                        .wrapping_sub(((counter).wrapping_div(4_u32))))
                                        as usize];
                                }
                            }
                        }
                        if (cell != 0) {
                            if (((*Map_136_get_mut()).Theater
                                as i32)
                                == (TheaterType_THEATER_DESERT as i32))
                            {
                                cell = ((cell as i32) + 128) as i16;
                            }
                        }
                        return (cell);
                    }
                    __v if __v == (SourceType_SOURCE_OCEAN as i32) => {
                        cell = (unsafe {
                            let _x: i32 =
                                ((unsafe { Random_Pick_165(0, (((*this).MapCellWidth) - (2))) })
                                    + ((*this).MapCellX));
                            let _y: i32 = (((*this).MapCellHeight) + ((*this).MapCellY));
                            XY_Cell_30(_x, _y)
                        });
                        break 'switch;
                    }
                    _ => {
                        return ((0) as i16);
                    }
                }
            };
            cell = ((cell as i32) & 4095) as i16;
            if (cell != 0)
                && (!(unsafe {
                    CellClass::Cell_Techno(
                        &raw const (*(unsafe {
                            MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), cell)
                        })),
                    )
                })
                .is_null())
            {
                cell = 0_i16;
            }
        }
        return (cell);
    }
pub unsafe fn Select_These(
        this: *mut Self,
        mut coord1: u32,
        mut coord2: u32,
        mut additive: bool,
    ) {
        let mut tcoord: u32 = (*this).TacticalCoord;
        coord1 = (unsafe { Coord_Add_36(tcoord, coord1) });
        coord2 = (unsafe { Coord_Add_36(tcoord, coord2) });
        let mut x1: i32 = ((unsafe { Coord_X_32(coord1) }) as i32);
        let mut x2: i32 = ((unsafe { Coord_X_32(coord2) }) as i32);
        let mut y1: i32 = ((unsafe { Coord_Y_33(coord1) }) as i32);
        let mut y2: i32 = ((unsafe { Coord_Y_33(coord2) }) as i32);
        if ((x1) > (x2)) {
            let mut temp: i32 = x1;
            x1 = x2;
            x2 = temp;
        }
        if ((y1) > (y2)) {
            let mut temp: i32 = y1;
            y1 = y2;
            y2 = temp;
        }
        if !(additive) {
            (unsafe { Unselect_All_199() });
        }
        (*AllowVoice_65_get_mut()) = true;
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    LayerClass::Count(
                        &raw const (*Layer_117_get_mut())
                            [(LayerType_LAYER_GROUND) as usize],
                    )
                }))
            {
                'for_body: {
                    let mut obj: *mut ObjectClass = (unsafe {
                        LayerClass::operator_index(
                            &raw const (*Layer_117_get_mut())
                                [(LayerType_LAYER_GROUND) as usize],
                            index,
                        )
                    });
                    let mut ocoord: u32 =
                        (unsafe { ObjectClass::Center_Coord(&raw const (*(obj).cast_const())) });
                    let mut x: i32 = ((unsafe { Coord_X_32(ocoord) }) as i32);
                    let mut y: i32 = ((unsafe { Coord_Y_33(ocoord) }) as i32);
                    if (((((((*(unsafe {
                        ObjectClass::Class_Of(&raw const (*(obj).cast_const()))
                    }))
                    .IsSelectable)
                        && (((unsafe { ObjectClass::What_Am_I(&raw const (*(obj).cast_const())) })
                            as i32)
                            != (RTTIType_RTTI_BUILDING as i32)))
                        && ((!(unsafe {
                            ObjectClass::Is_Techno(&raw const (*(obj).cast_const()))
                        })) || (!(unsafe {
                            TechnoClass::Is_Cloaked_2(
                                &raw const (*(obj as *mut TechnoClass).cast_const()),
                                (*PlayerPtr_57_get_mut()),
                            )
                        }))))
                        && ((x) >= (x1)))
                        && ((x) <= (x2)))
                        && ((y) >= (y1)))
                        && ((y) <= (y2))
                    {
                        let mut old_allow_voice: bool =
                            (*AllowVoice_65_get_mut());
                        let mut is_player_controlled: bool =
                            (((unsafe { ObjectClass::Owner(&raw const (*(obj).cast_const())) })
                                as i32)
                                == ((*(*(*PlayerPtr_57_get_mut()))
                                .Class)
                                    .House as i32));
                        (*AllowVoice_65_get_mut()) =
                            (((*AllowVoice_65_get_mut())
                                as i32)
                                & (is_player_controlled as i32))
                                != 0;
                        if (unsafe { ObjectClass::Select(&raw mut (*(obj as *mut ObjectClass)), true) }) {
                            if is_player_controlled {
                                old_allow_voice = false;
                            }
                        }
                        (*AllowVoice_65_get_mut()) =
                            old_allow_voice;
                    }
                }
                index.postfix_inc();
            }
        }
        {
            let mut air_index: i32 = 0;
            'loop_: while ((air_index)
                < (unsafe {
                    TypedPtrList_AircraftClass_::Count(
                        &raw const (*Aircraft_62_get_mut()),
                    )
                }))
            {
                'for_body: {
                    let mut aircraft: *mut AircraftClass = (unsafe {
                        TypedPtrList_AircraftClass_::Ptr(
                            &raw const (*Aircraft_62_get_mut()),
                            air_index,
                        )
                    });
                    let mut ocoord: u32 = (unsafe {
                        let _coord1: u32 =
                            (unsafe { ObjectClass::Center_Coord(&raw const (*(aircraft as *const ObjectClass))) });
                        let _coord2: u32 = (unsafe {
                            XY_Coord_31(
                                0_u16,
                                (-((unsafe { Pixel_To_Lepton_46((*aircraft).Altitude) }) as i32)
                                    as u16),
                            )
                        });
                        Coord_Add_36(_coord1, _coord2)
                    });
                    let mut x: i32 = ((unsafe { Coord_X_32(ocoord) }) as i32);
                    let mut y: i32 = ((unsafe { Coord_Y_33(ocoord) }) as i32);
                    if (((((((*(unsafe { ObjectClass::Class_Of(&raw const (*(aircraft as *const ObjectClass))) }))
                        .IsSelectable)
                        && (!(unsafe {
                            TechnoClass::Is_Cloaked_2(&raw const (*(aircraft as *const TechnoClass)),
                                (*PlayerPtr_57_get_mut()),
                            )
                        })))
                        && (!(unsafe {
                            ObjectClass::Is_Selected_By_Player(&raw const (*(aircraft as *const ObjectClass)))
                        })))
                        && ((x) >= (x1)))
                        && ((x) <= (x2)))
                        && ((y) >= (y1)))
                        && ((y) <= (y2))
                    {
                        let mut old_allow_voice: bool =
                            (*AllowVoice_65_get_mut());
                        let mut is_player_controlled: bool =
                            (((unsafe { ObjectClass::Owner(&raw const (*(aircraft as *const ObjectClass))) }) as i32)
                                == ((*(*(*PlayerPtr_57_get_mut()))
                                .Class)
                                    .House as i32));
                        (*AllowVoice_65_get_mut()) =
                            (((*AllowVoice_65_get_mut())
                                as i32)
                                & (is_player_controlled as i32))
                                != 0;
                        if (unsafe { ObjectClass::Select(&raw mut (*(aircraft as *mut ObjectClass)), true) }) {
                            if is_player_controlled {
                                old_allow_voice = false;
                            }
                        }
                        (*AllowVoice_65_get_mut()) =
                            old_allow_voice;
                    }
                }
                air_index.postfix_inc();
            }
        }
        let mut player_controlled_units: bool = false;
        let mut non_player_controlled_units: bool = false;
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe {
                    DynamicVectorArrayClass_ObjectClass_ptr__10__0_::Count_3(
                        &raw const (*CurrentObject_64_get_mut()),
                    )
                }))
                && ((!(player_controlled_units)) || (!(non_player_controlled_units)))
            {
                'for_body: {
                    let mut hptr: *mut HouseClass = (unsafe {
                        HouseClass::As_Pointer(
                            (unsafe {
                                ObjectClass :: Owner ( &raw const ( * ( ( * ( unsafe { DynamicVectorArrayClass_ObjectClass_ptr__10__0_ :: operator_index_5 ( &raw mut (*CurrentObject_64_get_mut()) , ( i as u32 ) , ) } ) ) ) .cast_const() ) , )
                            }),
                        )
                    });
                    if (((unsafe {
                        ObjectClass::Owner(
                            &raw const (*(*(unsafe {
                                DynamicVectorArrayClass_ObjectClass_ptr__10__0_::operator_index_5(
                                    &raw mut (*CurrentObject_64_get_mut()),
                                    (i as u32),
                                )
                            }))
                            .cast_const()),
                        )
                    }) as i32)
                        == ((*(*(*PlayerPtr_57_get_mut()))
                            .Class)
                            .House as i32))
                    {
                        player_controlled_units = true;
                    } else {
                        non_player_controlled_units = true;
                    }
                }
                i.prefix_inc();
            }
        }
        if (player_controlled_units) && (non_player_controlled_units) {
            {
                let mut i: i32 = 0;
                'loop_: while ((i)
                    < (unsafe {
                        DynamicVectorArrayClass_ObjectClass_ptr__10__0_::Count_3(
                            &raw const (*CurrentObject_64_get_mut()),
                        )
                    }))
                {
                    'for_body: {
                        let mut hptr: *mut HouseClass = (unsafe {
                            HouseClass::As_Pointer(
                                (unsafe {
                                    ObjectClass :: Owner ( &raw const ( * ( ( * ( unsafe { DynamicVectorArrayClass_ObjectClass_ptr__10__0_ :: operator_index_5 ( &raw mut (*CurrentObject_64_get_mut()) , ( i as u32 ) , ) } ) ) ) .cast_const() ) , )
                                }),
                            )
                        });
                        if (((unsafe {
                            ObjectClass :: Owner ( &raw const ( * ( ( * ( unsafe { DynamicVectorArrayClass_ObjectClass_ptr__10__0_ :: operator_index_5 ( &raw mut (*CurrentObject_64_get_mut()) , ( i as u32 ) , ) } ) ) ) .cast_const() ) , )
                        }) as i32)
                            != ((*(*(*PlayerPtr_57_get_mut()))
                                .Class)
                                .House as i32))
                        {
                            let mut count_before: i32 = (unsafe {
                                DynamicVectorArrayClass_ObjectClass_ptr__10__0_::Count_3(
                                    &raw const (*CurrentObject_64_get_mut()),
                                )
                            });
                            (unsafe {
                                ObjectClass::Unselect(
                                    &raw mut (*(*(unsafe {
                                        DynamicVectorArrayClass_ObjectClass_ptr__10__0_ :: operator_index_5 ( &raw mut (*CurrentObject_64_get_mut()) , ( i as u32 ) , )
                                    }))),
                                )
                            });
                            if ((count_before)
                                <= (unsafe {
                                    DynamicVectorArrayClass_ObjectClass_ptr__10__0_::Count_3(
                                        &raw const (*CurrentObject_64_get_mut()),
                                    )
                                }))
                            {
                                (unsafe {
                                    GlyphX_Debug_Print_182(
                                        c"Select_These failed to remove an object".as_ptr(),
                                    )
                                });
                                (unsafe {
                                    let mut _object: *const *mut ObjectClass = &(*(unsafe {
                                        DynamicVectorArrayClass_ObjectClass_ptr__10__0_ :: operator_index_5 ( &raw mut (*CurrentObject_64_get_mut()) , ( i as u32 ) , )
                                    }));
                                    DynamicVectorArrayClass_ObjectClass_ptr__10__0_::Delete_9(
                                        &raw mut (*CurrentObject_64_get_mut()),
                                        _object,
                                    )
                                });
                            }
                            i.prefix_dec();
                        }
                    }
                    i.prefix_inc();
                }
            }
        }
        if (!(additive)) && (player_controlled_units) {
            let mut any_to_exclude: bool = false;
            let mut all_to_exclude: bool = true;
            {
                let mut i: i32 = 0;
                'loop_: while ((i)
                    < (unsafe {
                        DynamicVectorArrayClass_ObjectClass_ptr__10__0_::Count_3(
                            &raw const (*CurrentObject_64_get_mut()),
                        )
                    }))
                {
                    'for_body: {
                        let mut exclude: bool = (unsafe {
                            should_exclude_from_selection_258(
                                (*(unsafe {
                                    DynamicVectorArrayClass_ObjectClass_ptr__10__0_ :: operator_index_5 ( &raw mut (*CurrentObject_64_get_mut()) , ( i as u32 ) , )
                                })),
                            )
                        });
                        any_to_exclude = ((any_to_exclude as i32) | (exclude as i32)) != 0;
                        all_to_exclude = ((all_to_exclude as i32) & (exclude as i32)) != 0;
                    }
                    i.prefix_inc();
                }
            }
            if (any_to_exclude) && (!(all_to_exclude)) {
                {
                    let mut i: i32 = 0;
                    'loop_: while ((i)
                        < (unsafe {
                            DynamicVectorArrayClass_ObjectClass_ptr__10__0_::Count_3(
                                &raw const (*CurrentObject_64_get_mut()),
                            )
                        }))
                    {
                        'for_body: {
                            if (unsafe {
                                should_exclude_from_selection_258(
                                    (*(unsafe {
                                        DynamicVectorArrayClass_ObjectClass_ptr__10__0_ :: operator_index_5 ( &raw mut (*CurrentObject_64_get_mut()) , ( i as u32 ) , )
                                    })),
                                )
                            }) {
                                let mut count_before: i32 = (unsafe {
                                    DynamicVectorArrayClass_ObjectClass_ptr__10__0_::Count_3(
                                        &raw const (*CurrentObject_64_get_mut()),
                                    )
                                });
                                (unsafe {
                                    ObjectClass::Unselect(
                                        &raw mut (*(*(unsafe {
                                            DynamicVectorArrayClass_ObjectClass_ptr__10__0_ :: operator_index_5 ( &raw mut (*CurrentObject_64_get_mut()) , ( i as u32 ) , )
                                        }))),
                                    )
                                });
                                if ((count_before)
                                    <= (unsafe {
                                        DynamicVectorArrayClass_ObjectClass_ptr__10__0_::Count_3(
                                            &raw const (*CurrentObject_64_get_mut()),
                                        )
                                    }))
                                {
                                    (unsafe {
                                        GlyphX_Debug_Print_182(
                                            c"Select_These failed to remove an object".as_ptr(),
                                        )
                                    });
                                    (unsafe {
                                        let mut _object: *const *mut ObjectClass = &(*(unsafe {
                                            DynamicVectorArrayClass_ObjectClass_ptr__10__0_ :: operator_index_5 ( &raw mut (*CurrentObject_64_get_mut()) , ( i as u32 ) , )
                                        }));
                                        DynamicVectorArrayClass_ObjectClass_ptr__10__0_::Delete_9(
                                            &raw mut (*CurrentObject_64_get_mut()),
                                            _object,
                                        )
                                    });
                                }
                                i.prefix_dec();
                            }
                        }
                        i.prefix_inc();
                    }
                }
            }
        }
        (*AllowVoice_65_get_mut()) = true;
    }
pub unsafe fn Refresh_Band(this: *mut Self) {
        if ((*this).IsRubberBand != 0) {
            let mut x1: i32 = (((*this).BandX) + ((*this).TacPixelX));
            let mut y1: i32 = (((*this).BandY) + ((*this).TacPixelY));
            let mut x2: i32 = (((*this).NewX) + ((*this).TacPixelX));
            let mut y2: i32 = (((*this).NewY) + ((*this).TacPixelY));
            if ((x1) > (x2)) {
                let mut temp: i32 = x1;
                x1 = x2;
                x2 = temp;
            }
            if ((y1) > (y2)) {
                let mut temp: i32 = y1;
                y1 = y2;
                y2 = temp;
            }
            let mut cell: i16 = 0_i16;
            {
                let mut y: i32 = y1;
                'loop_: while ((y) <= ((y2) + (24))) {
                    'for_body: {
                        cell = (unsafe {
                            let _y: i32 = (unsafe {
                                Bound_246(
                                    y,
                                    0,
                                    (((*this).TacPixelY)
                                        + (unsafe {
                                            Lepton_To_Pixel_45(((*this).TacLeptonHeight as u16))
                                        })),
                                )
                            });
                            DisplayClass::Click_Cell_Calc(this, x1, _y)
                        });
                        if ((cell as i32) != (-1_i32)) {
                            (unsafe {
                                CellClass::Redraw_Objects(
                                    &raw mut (*(unsafe {
                                        MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), cell)
                                    })),
                                    false,
                                )
                            });
                        }
                        cell = (unsafe {
                            let _y: i32 = (unsafe {
                                Bound_246(
                                    y,
                                    0,
                                    (((*this).TacPixelY)
                                        + (unsafe {
                                            Lepton_To_Pixel_45(((*this).TacLeptonHeight as u16))
                                        })),
                                )
                            });
                            DisplayClass::Click_Cell_Calc(this, x2, _y)
                        });
                        if ((cell as i32) != (-1_i32)) {
                            (unsafe {
                                CellClass::Redraw_Objects(
                                    &raw mut (*(unsafe {
                                        MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), cell)
                                    })),
                                    false,
                                )
                            });
                        }
                    }
                    y += 24;
                }
            }
            {
                let mut x: i32 = x1;
                'loop_: while ((x) <= ((x2) + (24))) {
                    'for_body: {
                        cell = (unsafe {
                            let _x: i32 = (unsafe {
                                Bound_246(
                                    x,
                                    0,
                                    (((*this).TacPixelX)
                                        + (unsafe {
                                            Lepton_To_Pixel_45(((*this).TacLeptonWidth as u16))
                                        })),
                                )
                            });
                            DisplayClass::Click_Cell_Calc(this, _x, y1)
                        });
                        if ((cell as i32) != (-1_i32)) {
                            (unsafe {
                                CellClass::Redraw_Objects(
                                    &raw mut (*(unsafe {
                                        MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), cell)
                                    })),
                                    false,
                                )
                            });
                        }
                        cell = (unsafe {
                            let _x: i32 = (unsafe {
                                Bound_246(
                                    x,
                                    0,
                                    (((*this).TacPixelX)
                                        + (unsafe {
                                            Lepton_To_Pixel_45(((*this).TacLeptonWidth as u16))
                                        })),
                                )
                            });
                            DisplayClass::Click_Cell_Calc(this, _x, y2)
                        });
                        if ((cell as i32) != (-1_i32)) {
                            (unsafe {
                                CellClass::Redraw_Objects(
                                    &raw mut (*(unsafe {
                                        MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), cell)
                                    })),
                                    false,
                                )
                            });
                        }
                    }
                    x += 24;
                }
            }
        }
    }
pub unsafe fn Mouse_Right_Press(this: *mut Self) {
        if (!((*this).PendingObjectPtr).is_null())
            && (unsafe {
                ObjectClass::Is_Techno(&raw const (*((*this).PendingObjectPtr).cast_const()))
            })
        {
            (*this).PendingObjectPtr = std::ptr::null_mut();
            (*this).PendingObject = std::ptr::null();
            (*this).PendingHouse = HousesType_HOUSE_NONE;
            (unsafe { DisplayClass::Set_Cursor_Shape(this, std::ptr::null()) });
        } else {
            if ((*this).IsRepairMode != 0) {
                (*this).IsRepairMode = (false as u32);
            } else {
                if ((*this).IsSellMode != 0) {
                    (*this).IsSellMode = (false as u32);
                } else {
                    if ((*this).IsTargettingMode != 0) {
                        (*this).IsTargettingMode = (false as u32);
                    } else {
                        (unsafe { Unselect_All_199() });
                    }
                }
            }
        }
        (unsafe { MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_NORMAL, false) });
    }
pub unsafe fn Mouse_Left_Up(
        this: *mut Self,
        mut shadow: bool,
        mut object: *mut ObjectClass,
        mut action: ActionType,
        mut wwsmall: bool,
    ) {
        (*this).IsTentative = (false as u32);
        if shadow {
            match (action as i32) {
                __v if __v == (ActionType_ACTION_GUARD_AREA as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_AREA_GUARD, wwsmall)
                    });
                }
                __v if __v == (ActionType_ACTION_NONE as i32) => {
                    (unsafe { MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_NORMAL, wwsmall) });
                }
                __v if __v == (ActionType_ACTION_NO_SELL as i32)
                    || __v == (ActionType_ACTION_SELL as i32)
                    || __v == (ActionType_ACTION_SELL_UNIT as i32) =>
                {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_NO_SELL_BACK, wwsmall)
                    });
                }
                __v if __v == (ActionType_ACTION_NO_REPAIR as i32)
                    || __v == (ActionType_ACTION_REPAIR as i32) =>
                {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_NO_REPAIR, wwsmall)
                    });
                }
                __v if __v == (ActionType_ACTION_ION as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_ION_CANNON, wwsmall)
                    });
                }
                __v if __v == (ActionType_ACTION_NUKE_BOMB as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_NUCLEAR_BOMB, wwsmall)
                    });
                }
                __v if __v == (ActionType_ACTION_AIR_STRIKE as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_AIR_STRIKE, wwsmall)
                    });
                }
                __v if __v == (ActionType_ACTION_NOMOVE as i32) => {
                    if ((unsafe {
                        DynamicVectorArrayClass_ObjectClass_ptr__10__0_::Count_3(
                            &raw const (*CurrentObject_64_get_mut()),
                        )
                    }) != 0)
                    {
                        let mut mouse_type: MouseType = MouseType_MOUSE_NO_MOVE;
                        {
                            let mut i: i32 = 0;
                            'loop_: while ((i)
                                < (unsafe {
                                    DynamicVectorArrayClass_ObjectClass_ptr__10__0_::Count_3(
                                        &raw const (*CurrentObject_64_get_mut()),
                                    )
                                }))
                            {
                                'for_body: {
                                    if (((unsafe {
                                        ObjectClass :: What_Am_I ( &raw const ( * ( ( * ( unsafe { DynamicVectorArrayClass_ObjectClass_ptr__10__0_ :: operator_index_5 ( &raw mut (*CurrentObject_64_get_mut()) , ( i as u32 ) , ) } ) ) ) .cast_const() ) , )
                                    }) as i32)
                                        != (RTTIType_RTTI_AIRCRAFT as i32))
                                    {
                                        mouse_type = MouseType_MOUSE_CAN_MOVE;
                                        break 'loop_;
                                    }
                                }
                                i.prefix_inc();
                            }
                        }
                        (unsafe { MapClass::Set_Default_Mouse(this as *mut MapClass, mouse_type, wwsmall) });
                    } else {
                        (unsafe { MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_CAN_MOVE, wwsmall) });
                    }
                }
                _ => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_CAN_MOVE, wwsmall)
                    });
                }
            }
        } else {
            'switch: {
                match { (action as i32) } {
                    __v if __v == (ActionType_ACTION_TOGGLE_SELECT as i32)
                        || __v == (ActionType_ACTION_SELECT as i32) =>
                    {
                        (unsafe {
                            MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_CAN_SELECT, wwsmall)
                        });
                        break 'switch;
                    }
                    __v if __v == (ActionType_ACTION_MOVE as i32) => {
                        (unsafe {
                            MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_CAN_MOVE, wwsmall)
                        });
                        break 'switch;
                    }
                    __v if __v == (ActionType_ACTION_GUARD_AREA as i32) => {
                        (unsafe {
                            MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_AREA_GUARD, wwsmall)
                        });
                        break 'switch;
                    }
                    __v if __v == (ActionType_ACTION_HARVEST as i32)
                        || __v == (ActionType_ACTION_ATTACK as i32) =>
                    {
                        (unsafe {
                            MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_CAN_ATTACK, wwsmall)
                        });
                        break 'switch;
                    }
                    __v if __v == (ActionType_ACTION_SABOTAGE as i32) => {
                        (unsafe {
                            MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_DEMOLITIONS, wwsmall)
                        });
                        break 'switch;
                    }
                    __v if __v == (ActionType_ACTION_ENTER as i32)
                        || __v == (ActionType_ACTION_CAPTURE as i32) =>
                    {
                        (unsafe {
                            MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_ENTER, wwsmall)
                        });
                        break 'switch;
                    }
                    __v if __v == (ActionType_ACTION_NOMOVE as i32) => {
                        (unsafe {
                            MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_NO_MOVE, wwsmall)
                        });
                        break 'switch;
                    }
                    __v if __v == (ActionType_ACTION_NO_SELL as i32) => {
                        (unsafe {
                            MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_NO_SELL_BACK, wwsmall)
                        });
                        break 'switch;
                    }
                    __v if __v == (ActionType_ACTION_NO_REPAIR as i32) => {
                        (unsafe {
                            MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_NO_REPAIR, wwsmall)
                        });
                        break 'switch;
                    }
                    __v if __v == (ActionType_ACTION_SELF as i32) => {
                        (unsafe {
                            MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_DEPLOY, wwsmall)
                        });
                        break 'switch;
                    }
                    __v if __v == (ActionType_ACTION_REPAIR as i32) => {
                        (unsafe {
                            MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_REPAIR, wwsmall)
                        });
                        break 'switch;
                    }
                    __v if __v == (ActionType_ACTION_SELL_UNIT as i32) => {
                        (unsafe {
                            MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_SELL_UNIT, wwsmall)
                        });
                        break 'switch;
                    }
                    __v if __v == (ActionType_ACTION_SELL as i32) => {
                        (unsafe {
                            MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_SELL_BACK, wwsmall)
                        });
                        break 'switch;
                    }
                    __v if __v == (ActionType_ACTION_ION as i32) => {
                        (unsafe {
                            MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_ION_CANNON, wwsmall)
                        });
                        break 'switch;
                    }
                    __v if __v == (ActionType_ACTION_NUKE_BOMB as i32) => {
                        (unsafe {
                            MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_NUCLEAR_BOMB, wwsmall)
                        });
                        break 'switch;
                    }
                    __v if __v == (ActionType_ACTION_AIR_STRIKE as i32) => {
                        (unsafe {
                            MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_AIR_STRIKE, wwsmall)
                        });
                        break 'switch;
                    }
                    __v if __v == (ActionType_ACTION_TOGGLE_PRIMARY as i32) => {
                        (unsafe {
                            MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_DEPLOY, wwsmall)
                        });
                        break 'switch;
                    }
                    _ => {
                        (unsafe {
                            MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_NORMAL, wwsmall)
                        });
                        break 'switch;
                    }
                }
            };
        }
    }
pub unsafe fn Mouse_Left_Release(
        this: *mut Self,
        mut cell: i16,
        mut x: i32,
        mut y: i32,
        mut object: *mut ObjectClass,
        mut action: ActionType,
        mut wwsmall: bool,
    ) {
        if !((*this).PendingObjectPtr).is_null() {
            if (*this).ProximityCheck {
                (unsafe {
                    let mut _ev: EventClass = std::mem::zeroed();
                    EventClass::construct_1(
                        &raw mut _ev,
                        EventClass_EventType_PLACE,
                        (unsafe {
                            ObjectClass::What_Am_I(
                                &raw const (*((*this).PendingObjectPtr).cast_const()),
                            )
                        }),
                        (((cell as i32) + ((*this).ZoneOffset as i32)) as i16),
                    );
                    EventListClass::Add(
                        &raw mut (*OutList_95_get_mut()),
                        &mut _ev,
                    )
                });
            } else {
                (unsafe {
                    Speak_181((*VOX_DEPLOY_23_get_mut()))
                });
            }
        } else {
            if ((*this).IsRubberBand != 0) {
                (unsafe { DisplayClass::Refresh_Band(this) });
                (unsafe {
                    let _coord1: u32 = (unsafe {
                        let _x: i32 = (*this).BandX;
                        let _y: i32 = (*this).BandY;
                        XYPixel_Coord_240(_x, _y)
                    });
                    let _coord2: u32 = (unsafe { XYPixel_Coord_240(x, y) });
                    DisplayClass::Select_These(this, _coord1, _coord2, false)
                });
                (unsafe { MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_NORMAL, wwsmall) });
                (*this).IsRubberBand = (false as u32);
                (*this).IsTentative = (false as u32);
                (*Map_136_get_mut()).IsToRedraw =
                    (true as u32);
                (unsafe {
                    MapClass::Flag_To_Redraw(
                        &raw mut (*(Map_136_get_mut() as *mut DisplayClass as *mut MapClass)),
                        false,
                    )
                });
            } else {
                if ((action as i32) == (ActionType_ACTION_TOGGLE_SELECT as i32)) {
                    if (!(!(object).is_null()))
                        || (!((unsafe {
                            DynamicVectorArrayClass_ObjectClass_ptr__10__0_::Count_3(
                                &raw const (*CurrentObject_64_get_mut()),
                            )
                        }) != 0))
                    {
                        action = ActionType_ACTION_SELECT;
                    } else {
                        if (unsafe {
                            ObjectClass::Is_Selected_By_Player(&raw const (*(object).cast_const()))
                        }) {
                            (unsafe { ObjectClass::Unselect(&raw mut (*(object as *mut ObjectClass))) });
                        } else {
                            (unsafe { ObjectClass::Select(&raw mut (*(object as *mut ObjectClass)), true) });
                        }
                    }
                }
                if ((action as i32) == (ActionType_ACTION_SELECT as i32))
                    || (((((action as i32) == (ActionType_ACTION_NONE as i32))
                        && (!(object).is_null()))
                        && ((*(unsafe {
                            ObjectClass::Class_Of(&raw const (*(object).cast_const()))
                        }))
                        .IsSelectable))
                        && (!(unsafe {
                            ObjectClass::Is_Selected_By_Player(&raw const (*(object).cast_const()))
                        })))
                {
                    if (unsafe {
                        ObjectClass::Is_Selected_By_Player(&raw const (*(object).cast_const()))
                    }) {
                        (unsafe { ObjectClass::Unselect(&raw mut (*(object as *mut ObjectClass))) });
                    }
                    if (unsafe { ObjectClass::Select(&raw mut (*(object as *mut ObjectClass)), true) }) {
                        (unsafe { Unselect_All_Except_200(object) });
                        (unsafe {
                            MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_NORMAL, wwsmall)
                        });
                    }
                }
                if (((action as i32) != (ActionType_ACTION_NONE as i32))
                    && ((action as i32) != (ActionType_ACTION_SELECT as i32)))
                    && ((action as i32) != (ActionType_ACTION_TOGGLE_SELECT as i32))
                {
                    let mut doflash: bool = true;
                    (*AllowVoice_65_get_mut()) = true;
                    {
                        let mut index: i32 = 0;
                        'loop_: while ((index)
                            < (unsafe {
                                DynamicVectorArrayClass_ObjectClass_ptr__10__0_::Count_3(
                                    &raw const (*CurrentObject_64_get_mut()),
                                )
                            }))
                        {
                            'for_body: {
                                let mut tobject: *mut ObjectClass = (*(unsafe {
                                    DynamicVectorArrayClass_ObjectClass_ptr__10__0_ :: operator_index_5 ( &raw mut (*CurrentObject_64_get_mut()) , ( index as u32 ) , )
                                }));
                                let mut action: ActionType = ActionType_ACTION_NONE;
                                if !(object).is_null() {
                                    action = (unsafe {
                                        ObjectClass::What_Action_24(
                                            &raw const (*(tobject).cast_const()),
                                            (object).cast_const(),
                                        )
                                    });
                                    (unsafe {
                                        ObjectClass::Active_Click_With_22(&raw mut (*(tobject as *mut ObjectClass)),
                                            action,
                                            (object).cast_const(),
                                        )
                                    });
                                } else {
                                    action = (unsafe {
                                        ObjectClass::What_Action_25(
                                            &raw const (*(tobject).cast_const()),
                                            cell,
                                        )
                                    });
                                    (unsafe {
                                        ObjectClass::Active_Click_With_23(&raw mut (*(tobject as *mut ObjectClass)),
                                            action,
                                            cell,
                                        )
                                    });
                                }
                                if ((action as i32) != (ActionType_ACTION_NONE as i32)) {
                                    (*AllowVoice_65_get_mut()) = false;
                                }
                            }
                            index.postfix_inc();
                        }
                    }
                    (*AllowVoice_65_get_mut()) = true;
                    if ((action as i32) == (ActionType_ACTION_REPAIR as i32))
                        && (((unsafe {
                            ObjectClass::What_Am_I(&raw const (*(object).cast_const()))
                        }) as i32)
                            == (RTTIType_RTTI_BUILDING as i32))
                    {
                        (unsafe {
                            let mut _ev: EventClass = std::mem::zeroed();
                            EventClass::construct_2(
                                &raw mut _ev,
                                EventClass_EventType_REPAIR,
                                (unsafe {
                                    ObjectClass::As_Target(&raw const (*(object).cast_const()))
                                }),
                            );
                            EventListClass::Add(
                                &raw mut (*OutList_95_get_mut()),
                                &mut _ev,
                            )
                        });
                    }
                    if ((action as i32) == (ActionType_ACTION_SELL_UNIT as i32))
                        && (!(object).is_null())
                    {
                        'switch: {
                            match {
                                ((unsafe {
                                    ObjectClass::What_Am_I(&raw const (*(object).cast_const()))
                                }) as i32)
                            } {
                                __v if __v == (RTTIType_RTTI_AIRCRAFT as i32)
                                    || __v == (RTTIType_RTTI_UNIT as i32) =>
                                {
                                    (unsafe {
                                        let mut _ev: EventClass = std::mem::zeroed();
                                        EventClass::construct_2(
                                            &raw mut _ev,
                                            EventClass_EventType_SELL,
                                            (unsafe {
                                                ObjectClass::As_Target(
                                                    &raw const (*(object).cast_const()),
                                                )
                                            }),
                                        );
                                        EventListClass::Add(
                                            &raw mut (*OutList_95_get_mut()),
                                            &mut _ev,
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
                    if ((action as i32) == (ActionType_ACTION_SELL as i32)) {
                        if !(object).is_null() {
                            (unsafe {
                                let mut _ev: EventClass = std::mem::zeroed();
                                EventClass::construct_2(
                                    &raw mut _ev,
                                    EventClass_EventType_SELL,
                                    (unsafe {
                                        ObjectClass::As_Target(&raw const (*(object).cast_const()))
                                    }),
                                );
                                EventListClass::Add(
                                    &raw mut (*OutList_95_get_mut()),
                                    &mut _ev,
                                )
                            });
                        } else {
                            (unsafe {
                                let mut _ev: EventClass = std::mem::zeroed();
                                EventClass::construct_2(
                                    &raw mut _ev,
                                    EventClass_EventType_SELL,
                                    (unsafe { As_Target_184(cell) }),
                                );
                                EventListClass::Add(
                                    &raw mut (*OutList_95_get_mut()),
                                    &mut _ev,
                                )
                            });
                        }
                    }
                    if ((action as i32) == (ActionType_ACTION_ION as i32)) {
                        (unsafe {
                            let mut _ev: EventClass = std::mem::zeroed();
                            EventClass::construct_4(
                                &raw mut _ev,
                                EventClass_EventType_SPECIAL_PLACE,
                                SpecialWeaponType_SPC_ION_CANNON,
                                cell,
                            );
                            EventListClass::Add(
                                &raw mut (*OutList_95_get_mut()),
                                &mut _ev,
                            )
                        });
                    }
                    if ((action as i32) == (ActionType_ACTION_NUKE_BOMB as i32)) {
                        (unsafe {
                            let mut _ev: EventClass = std::mem::zeroed();
                            EventClass::construct_4(
                                &raw mut _ev,
                                EventClass_EventType_SPECIAL_PLACE,
                                SpecialWeaponType_SPC_NUCLEAR_BOMB,
                                cell,
                            );
                            EventListClass::Add(
                                &raw mut (*OutList_95_get_mut()),
                                &mut _ev,
                            )
                        });
                    }
                    if ((action as i32) == (ActionType_ACTION_AIR_STRIKE as i32)) {
                        (unsafe {
                            let mut _ev: EventClass = std::mem::zeroed();
                            EventClass::construct_4(
                                &raw mut _ev,
                                EventClass_EventType_SPECIAL_PLACE,
                                SpecialWeaponType_SPC_AIR_STRIKE,
                                cell,
                            );
                            EventListClass::Add(
                                &raw mut (*OutList_95_get_mut()),
                                &mut _ev,
                            )
                        });
                    }
                }
                (*this).IsTentative = (false as u32);
            }
        }
    }
pub unsafe fn Mouse_Left_Press(this: *mut Self, mut x: i32, mut y: i32) {
        if (((!((*this).IsRepairMode != 0)) && (!((*this).IsSellMode != 0)))
            && (!((*this).IsTargettingMode != 0)))
            && (!(!((*this).PendingObject).is_null()))
        {
            (*this).IsTentative = (true as u32);
            (*this).BandX = x;
            (*this).BandY = y;
            (*this).NewX = x;
            (*this).NewY = y;
        }
    }
pub unsafe fn Mouse_Left_Held(this: *mut Self, mut x: i32, mut y: i32) {
        if ((*this).IsRubberBand != 0) {
            if ((x) != ((*this).NewX)) || ((y) != ((*this).NewY)) {
                x = (unsafe {
                    Bound_246(
                        x,
                        0,
                        ((unsafe { Lepton_To_Pixel_45(((*this).TacLeptonWidth as u16)) }) - (1)),
                    )
                });
                y = (unsafe {
                    Bound_246(
                        y,
                        0,
                        ((unsafe { Lepton_To_Pixel_45(((*this).TacLeptonHeight as u16)) }) - (1)),
                    )
                });
                (unsafe { DisplayClass::Refresh_Band(this) });
                (*this).NewX = x;
                (*this).NewY = y;
                (*this).IsToRedraw = (true as u32);
                (unsafe { MapClass::Flag_To_Redraw(this as *mut MapClass, false) });
            }
        } else {
            if ((*this).IsTentative != 0) {
                if ((if (((x) - ((*this).BandX)) < (0)) {
                    -((x) - ((*this).BandX))
                } else {
                    ((x) - ((*this).BandX))
                }) > (4))
                    || ((if (((y) - ((*this).BandY)) < (0)) {
                        -((y) - ((*this).BandY))
                    } else {
                        ((y) - ((*this).BandY))
                    }) > (4))
                {
                    (*this).IsRubberBand = (true as u32);
                    x = (unsafe {
                        Bound_246(
                            x,
                            0,
                            ((unsafe { Lepton_To_Pixel_45(((*this).TacLeptonWidth as u16)) })
                                - (1)),
                        )
                    });
                    y = (unsafe {
                        Bound_246(
                            y,
                            0,
                            ((unsafe { Lepton_To_Pixel_45(((*this).TacLeptonHeight as u16)) })
                                - (1)),
                        )
                    });
                    (*this).NewX = x;
                    (*this).NewY = y;
                    (*this).IsToRedraw = (true as u32);
                    (unsafe { MapClass::Flag_To_Redraw(this as *mut MapClass, false) });
                }
            }
        }
    }
pub unsafe fn Set_Tactical_Position(this: *mut Self, mut coord: u32) {
        let mut xx: i32 = 0;
        let mut yy: i32 = 0;
        (unsafe {
            let _w: i32 = (*this).TacLeptonWidth;
            let _h: i32 = (*this).TacLeptonHeight;
            let _width: i32 = (((unsafe { Cell_To_Lepton_43((*this).MapCellWidth) }) as i32)
                + (*GlyphXClientSidebarWidthInLeptons_89_get_mut()));
            let _height: i32 = ((unsafe { Cell_To_Lepton_43((*this).MapCellHeight) }) as i32);
            Confine_Rect_168(
                (&mut xx as *mut i32),
                (&mut yy as *mut i32),
                _w,
                _h,
                _width,
                _height,
            )
        });
        coord = (unsafe {
            let _x: u16 =
                (((xx) + ((unsafe { Cell_To_Lepton_43((*this).MapCellX) }) as i32)) as u16);
            let _y: u16 =
                (((yy) + ((unsafe { Cell_To_Lepton_43((*this).MapCellY) }) as i32)) as u16);
            XY_Coord_31(_x, _y)
        });
        if ((*ScenarioInit_87_get_mut()) != 0) {
            (*this).TacticalCoord = coord;
        }
        (*this).DesiredTacticalCoord = coord;
        (*this).IsToRedraw = (true as u32);
        (unsafe { MapClass::Flag_To_Redraw(this as *mut MapClass, false) });
    }
pub unsafe fn Compute_Start_Pos(this: *mut Self, mut x: *mut i64, mut y: *mut i64) {
        (*x) = 0_i64;
        (*y) = 0_i64;
        let mut num: i64 = 0_i64;
        let mut i: i32 = 0_i32;
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                TypedPtrList_InfantryClass_::Count(
                    &raw const (*Infantry_58_get_mut()),
                )
            }))
        {
            'for_body: {
                let mut infp: *mut InfantryClass = (unsafe {
                    TypedPtrList_InfantryClass_::Ptr(
                        &raw const (*Infantry_58_get_mut()),
                        i,
                    )
                });
                if (!((*infp).IsInLimbo))
                    && (((*infp).House)
                        == (*PlayerPtr_57_get_mut()))
                {
                    (*x) += ((unsafe { Coord_XCell_39((*infp).Coord) }) as i64);
                    (*y) += ((unsafe { Coord_YCell_40((*infp).Coord) }) as i64);
                    num.postfix_inc();
                }
            }
            i.postfix_inc();
        }
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                TypedPtrList_UnitClass_::Count(
                    &raw const (*Units_59_get_mut()),
                )
            }))
        {
            'for_body: {
                let mut unitp: *mut UnitClass = (unsafe {
                    TypedPtrList_UnitClass_::Ptr(
                        &raw const (*Units_59_get_mut()),
                        i,
                    )
                });
                if (!((*unitp).IsInLimbo))
                    && (((*unitp).House)
                        == (*PlayerPtr_57_get_mut()))
                {
                    (*x) += ((unsafe { Coord_XCell_39((*unitp).Coord) }) as i64);
                    (*y) += ((unsafe { Coord_YCell_40((*unitp).Coord) }) as i64);
                    num.postfix_inc();
                }
            }
            i.postfix_inc();
        }
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                TypedPtrList_BuildingClass_::Count(
                    &raw const (*Buildings_60_get_mut()),
                )
            }))
        {
            'for_body: {
                let mut bldgp: *mut BuildingClass = (unsafe {
                    TypedPtrList_BuildingClass_::Ptr(
                        &raw const (*Buildings_60_get_mut()),
                        i,
                    )
                });
                if (!((*bldgp).IsInLimbo))
                    && (((*bldgp).House)
                        == (*PlayerPtr_57_get_mut()))
                {
                    (*x) += (((unsafe { Coord_XCell_39((*bldgp).Coord) }) as i64) << (4));
                    (*y) += (((unsafe { Coord_YCell_40((*bldgp).Coord) }) as i64) << (4));
                    num += 16_i64;
                }
            }
            i.postfix_inc();
        }
        if ((num) > (0_i64)) {
            (*x) /= num;
        } else {
            (*x) = 0_i64;
        }
        if ((num) > (0_i64)) {
            (*y) /= num;
        } else {
            (*y) = 0_i64;
        }
    }
pub unsafe fn Sell_Mode_Control(this: *mut Self, mut control: i32) {
        let mut mode: bool = ((*this).IsSellMode != 0);
        'switch: {
            match { control } {
                __v if __v == 0 => {
                    mode = false;
                    break 'switch;
                }
                __v if __v == -1_i32 => {
                    mode = (((*this).IsSellMode) == (false as u32));
                    break 'switch;
                }
                __v if __v == 1 => {
                    mode = true;
                    break 'switch;
                }
                _ => {}
            }
        };
        if ((mode as u32) != ((*this).IsSellMode)) && (!(!((*this).PendingObject).is_null())) {
            (*this).IsRepairMode = (false as u32);
            if (mode) && ((*(*PlayerPtr_57_get_mut())).BScan) {
                (*this).IsSellMode = (true as u32);
                (unsafe { Unselect_All_199() });
            } else {
                (*this).IsSellMode = (false as u32);
                (unsafe { MapClass::Revert_Mouse_Shape(this as *mut MapClass) });
            }
        }
    }
pub unsafe fn Repair_Mode_Control(this: *mut Self, mut control: i32) {
        let mut mode: bool = ((*this).IsRepairMode != 0);
        'switch: {
            match { control } {
                __v if __v == 0 => {
                    mode = false;
                    break 'switch;
                }
                __v if __v == -1_i32 => {
                    mode = (((*this).IsRepairMode) == (false as u32));
                    break 'switch;
                }
                __v if __v == 1 => {
                    mode = true;
                    break 'switch;
                }
                _ => {}
            }
        };
        if ((mode as u32) != ((*this).IsRepairMode)) && (!(!((*this).PendingObject).is_null())) {
            (*this).IsSellMode = (false as u32);
            if (mode) && ((*(*PlayerPtr_57_get_mut())).BScan) {
                (*this).IsRepairMode = (true as u32);
                (unsafe { Unselect_All_199() });
            } else {
                (*this).IsRepairMode = (false as u32);
                (unsafe { MapClass::Revert_Mouse_Shape(this as *mut MapClass) });
            }
        }
    }
pub unsafe fn In_View(this: *mut Self, mut cell: i16) -> bool {
        let mut coord: u32 =
            ((((unsafe { Cell_Coord_35(cell) }) as i64) & (4278255360_i64)) as u32);
        let mut tcoord: u32 = ((((*this).TacticalCoord as i64) & (4278255360_i64)) as u32);
        if ((((unsafe { Coord_X_32(coord) }) as i32) - ((unsafe { Coord_X_32(tcoord) }) as i32))
            > (((*this).TacLeptonWidth) + (255)))
        {
            return (false);
        }
        if ((((unsafe { Coord_Y_33(coord) }) as i32) - ((unsafe { Coord_Y_33(tcoord) }) as i32))
            > (((*this).TacLeptonHeight) + (255)))
        {
            return (false);
        }
        return (true);
    }
pub unsafe fn Closest_Free_Spot(this: *const Self, mut coord: u32, mut any: bool) -> u32 {
        if (((coord) & (3221274624_u32)) != 0) {
            return ((8388736) as u32);
        }
        return (unsafe {
            let _coord: u32 = coord;
            CellClass::Closest_Free_Spot(
                &raw const (*(unsafe {
                    MapClass::operator_index_27(&raw const (*(this as *const MapClass)),
                        (unsafe { Coord_Cell_34(coord) }),
                    )
                })),
                _coord,
                any,
            )
        });
    }
pub unsafe fn Is_Spot_Free(this: *const Self, mut coord: u32) -> bool {
        return (unsafe {
            let _spot: i32 = (unsafe { CellClass::Spot_Index(coord) });
            CellClass::Is_Spot_Free(
                &raw const (*(unsafe {
                    MapClass::operator_index_27(&raw const (*(this as *const MapClass)),
                        (unsafe { Coord_Cell_34(coord) }),
                    )
                })),
                _spot,
            )
        });
    }
pub unsafe fn Center_Map(this: *mut Self) -> u32 {
        if ((unsafe {
            DynamicVectorArrayClass_ObjectClass_ptr__10__0_::Count_3(
                &raw const (*CurrentObject_64_get_mut()),
            )
        }) != 0)
        {
            let mut x: u32 = 0_u32;
            let mut y: u32 = 0_u32;
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        DynamicVectorArrayClass_ObjectClass_ptr__10__0_::Count_3(
                            &raw const (*CurrentObject_64_get_mut()),
                        )
                    }))
                {
                    'for_body: {
                        let mut coord: u32 = (unsafe {
                            ObjectClass :: Center_Coord ( &raw const ( * ( ( * ( unsafe { DynamicVectorArrayClass_ObjectClass_ptr__10__0_ :: operator_index_5 ( &raw mut (*CurrentObject_64_get_mut()) , ( index as u32 ) , ) } ) ) ) .cast_const() ) , )
                        });
                        x = (x).wrapping_add(((unsafe { Coord_X_32(coord) }) as u32));
                        y = (y).wrapping_add(((unsafe { Coord_Y_33(coord) }) as u32));
                    }
                    index.postfix_inc();
                }
            }
            x = (x).wrapping_div(
                ((unsafe {
                    DynamicVectorArrayClass_ObjectClass_ptr__10__0_::Count_3(
                        &raw const (*CurrentObject_64_get_mut()),
                    )
                }) as u32),
            );
            y = (y).wrapping_div(
                ((unsafe {
                    DynamicVectorArrayClass_ObjectClass_ptr__10__0_::Count_3(
                        &raw const (*CurrentObject_64_get_mut()),
                    )
                }) as u32),
            );
            (unsafe {
                let _coord: u32 = (unsafe {
                    let _x: u16 =
                        (((x).wrapping_sub(((((*this).TacLeptonWidth) / (2)) as u32))) as u16);
                    let _y: u16 =
                        (((y).wrapping_sub(((((*this).TacLeptonHeight) / (2)) as u32))) as u16);
                    XY_Coord_31(_x, _y)
                });
                DisplayClass::Set_Tactical_Position(this, _coord)
            });
            return (unsafe { XY_Coord_31((x as u16), (y as u16)) });
        }
        return 0_u32;
    }
}
impl Default for DisplayClass {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
pub unsafe fn Copy_Name_80(mut dst: *mut c_char, mut src: *const c_char, mut cap: i32) {
    let mut i: i32 = 0;
    if !(src).is_null() {
        'loop_: while ((*src.offset((i) as isize)) != 0) && ((i) < ((cap) - (1))) {
            (*dst.offset((i) as isize)) = (*src.offset((i) as isize));
            i.postfix_inc();
        }
    }
    (*dst.offset((i) as isize)) = (0 as c_char);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_MouseX_99_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_MouseX_99_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_MouseX_99_SyncCell<T> {}
unsafe impl<T> Send for Stub_MouseX_99_SyncCell<T> {}

unsafe fn __static_init_Stub_MouseX_99() -> Stub_MouseX_99_SyncCell<i32> {
    Stub_MouseX_99_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_MouseX_99: std::sync::OnceLock<Stub_MouseX_99_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_MouseX_99_get() -> &'static i32 {
    &Stub_MouseX_99.get_or_init(|| unsafe { __static_init_Stub_MouseX_99() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_MouseX_99_get_mut() -> &'static mut i32 {
    let cell = Stub_MouseX_99.get_or_init(|| unsafe { __static_init_Stub_MouseX_99() });
    &mut (*(cell as *const Stub_MouseX_99_SyncCell<i32> as *mut Stub_MouseX_99_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_MouseY_100_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_MouseY_100_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_MouseY_100_SyncCell<T> {}
unsafe impl<T> Send for Stub_MouseY_100_SyncCell<T> {}

unsafe fn __static_init_Stub_MouseY_100() -> Stub_MouseY_100_SyncCell<i32> {
    Stub_MouseY_100_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_MouseY_100: std::sync::OnceLock<Stub_MouseY_100_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_MouseY_100_get() -> &'static i32 {
    &Stub_MouseY_100.get_or_init(|| unsafe { __static_init_Stub_MouseY_100() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_MouseY_100_get_mut() -> &'static mut i32 {
    let cell = Stub_MouseY_100.get_or_init(|| unsafe { __static_init_Stub_MouseY_100() });
    &mut (*(cell as *const Stub_MouseY_100_SyncCell<i32> as *mut Stub_MouseY_100_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_ShiftDown_101_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_ShiftDown_101_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_ShiftDown_101_SyncCell<T> {}
unsafe impl<T> Send for Stub_ShiftDown_101_SyncCell<T> {}

unsafe fn __static_init_Stub_ShiftDown_101() -> Stub_ShiftDown_101_SyncCell<i32> {
    Stub_ShiftDown_101_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_ShiftDown_101: std::sync::OnceLock<Stub_ShiftDown_101_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_ShiftDown_101_get() -> &'static i32 {
    &Stub_ShiftDown_101.get_or_init(|| unsafe { __static_init_Stub_ShiftDown_101() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_ShiftDown_101_get_mut() -> &'static mut i32 {
    let cell = Stub_ShiftDown_101.get_or_init(|| unsafe { __static_init_Stub_ShiftDown_101() });
    &mut (*(cell as *const Stub_ShiftDown_101_SyncCell<i32> as *mut Stub_ShiftDown_101_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_TargetLegalFlag_102_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_TargetLegalFlag_102_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_TargetLegalFlag_102_SyncCell<T> {}
unsafe impl<T> Send for Stub_TargetLegalFlag_102_SyncCell<T> {}

unsafe fn __static_init_Stub_TargetLegalFlag_102() -> Stub_TargetLegalFlag_102_SyncCell<i32> {
    Stub_TargetLegalFlag_102_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_TargetLegalFlag_102: std::sync::OnceLock<Stub_TargetLegalFlag_102_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_TargetLegalFlag_102_get() -> &'static i32 {
    &Stub_TargetLegalFlag_102.get_or_init(|| unsafe { __static_init_Stub_TargetLegalFlag_102() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_TargetLegalFlag_102_get_mut() -> &'static mut i32 {
    let cell = Stub_TargetLegalFlag_102.get_or_init(|| unsafe { __static_init_Stub_TargetLegalFlag_102() });
    &mut (*(cell as *const Stub_TargetLegalFlag_102_SyncCell<i32> as *mut Stub_TargetLegalFlag_102_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_AsObjectPtr_103_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_AsObjectPtr_103_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_AsObjectPtr_103_SyncCell<T> {}
unsafe impl<T> Send for Stub_AsObjectPtr_103_SyncCell<T> {}

unsafe fn __static_init_Stub_AsObjectPtr_103() -> Stub_AsObjectPtr_103_SyncCell<*mut ObjectClass> {
    Stub_AsObjectPtr_103_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static Stub_AsObjectPtr_103: std::sync::OnceLock<Stub_AsObjectPtr_103_SyncCell<*mut ObjectClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_AsObjectPtr_103_get() -> &'static *mut ObjectClass {
    &Stub_AsObjectPtr_103.get_or_init(|| unsafe { __static_init_Stub_AsObjectPtr_103() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_AsObjectPtr_103_get_mut() -> &'static mut *mut ObjectClass {
    let cell = Stub_AsObjectPtr_103.get_or_init(|| unsafe { __static_init_Stub_AsObjectPtr_103() });
    &mut (*(cell as *const Stub_AsObjectPtr_103_SyncCell<*mut ObjectClass> as *mut Stub_AsObjectPtr_103_SyncCell<*mut ObjectClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_TypeInitCount_104_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_TypeInitCount_104_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_TypeInitCount_104_SyncCell<T> {}
unsafe impl<T> Send for Stub_TypeInitCount_104_SyncCell<T> {}

unsafe fn __static_init_Stub_TypeInitCount_104() -> Stub_TypeInitCount_104_SyncCell<i32> {
    Stub_TypeInitCount_104_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_TypeInitCount_104: std::sync::OnceLock<Stub_TypeInitCount_104_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_TypeInitCount_104_get() -> &'static i32 {
    &Stub_TypeInitCount_104.get_or_init(|| unsafe { __static_init_Stub_TypeInitCount_104() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_TypeInitCount_104_get_mut() -> &'static mut i32 {
    let cell = Stub_TypeInitCount_104.get_or_init(|| unsafe { __static_init_Stub_TypeInitCount_104() });
    &mut (*(cell as *const Stub_TypeInitCount_104_SyncCell<i32> as *mut Stub_TypeInitCount_104_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_TypeInitLast_137_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_TypeInitLast_137_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_TypeInitLast_137_SyncCell<T> {}
unsafe impl<T> Send for Stub_TypeInitLast_137_SyncCell<T> {}

unsafe fn __static_init_Stub_TypeInitLast_137() -> Stub_TypeInitLast_137_SyncCell<[i32; 16]> {
    Stub_TypeInitLast_137_SyncCell(unsafe {  [0_i32; 16] 
    })
}

/// The static, initialised exactly once.
pub static Stub_TypeInitLast_137: std::sync::OnceLock<Stub_TypeInitLast_137_SyncCell<[i32; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_TypeInitLast_137_get() -> &'static [i32; 16] {
    &Stub_TypeInitLast_137.get_or_init(|| unsafe { __static_init_Stub_TypeInitLast_137() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_TypeInitLast_137_get_mut() -> &'static mut [i32; 16] {
    let cell = Stub_TypeInitLast_137.get_or_init(|| unsafe { __static_init_Stub_TypeInitLast_137() });
    &mut (*(cell as *const Stub_TypeInitLast_137_SyncCell<[i32; 16]> as *mut Stub_TypeInitLast_137_SyncCell<[i32; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_HideMouseCount_138_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_HideMouseCount_138_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_HideMouseCount_138_SyncCell<T> {}
unsafe impl<T> Send for Stub_HideMouseCount_138_SyncCell<T> {}

unsafe fn __static_init_Stub_HideMouseCount_138() -> Stub_HideMouseCount_138_SyncCell<i32> {
    Stub_HideMouseCount_138_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_HideMouseCount_138: std::sync::OnceLock<Stub_HideMouseCount_138_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_HideMouseCount_138_get() -> &'static i32 {
    &Stub_HideMouseCount_138.get_or_init(|| unsafe { __static_init_Stub_HideMouseCount_138() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_HideMouseCount_138_get_mut() -> &'static mut i32 {
    let cell = Stub_HideMouseCount_138.get_or_init(|| unsafe { __static_init_Stub_HideMouseCount_138() });
    &mut (*(cell as *const Stub_HideMouseCount_138_SyncCell<i32> as *mut Stub_HideMouseCount_138_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_ShowMouseCount_139_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_ShowMouseCount_139_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_ShowMouseCount_139_SyncCell<T> {}
unsafe impl<T> Send for Stub_ShowMouseCount_139_SyncCell<T> {}

unsafe fn __static_init_Stub_ShowMouseCount_139() -> Stub_ShowMouseCount_139_SyncCell<i32> {
    Stub_ShowMouseCount_139_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_ShowMouseCount_139: std::sync::OnceLock<Stub_ShowMouseCount_139_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_ShowMouseCount_139_get() -> &'static i32 {
    &Stub_ShowMouseCount_139.get_or_init(|| unsafe { __static_init_Stub_ShowMouseCount_139() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_ShowMouseCount_139_get_mut() -> &'static mut i32 {
    let cell = Stub_ShowMouseCount_139.get_or_init(|| unsafe { __static_init_Stub_ShowMouseCount_139() });
    &mut (*(cell as *const Stub_ShowMouseCount_139_SyncCell<i32> as *mut Stub_ShowMouseCount_139_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SpeakCount_140_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SpeakCount_140_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SpeakCount_140_SyncCell<T> {}
unsafe impl<T> Send for Stub_SpeakCount_140_SyncCell<T> {}

unsafe fn __static_init_Stub_SpeakCount_140() -> Stub_SpeakCount_140_SyncCell<i32> {
    Stub_SpeakCount_140_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_SpeakCount_140: std::sync::OnceLock<Stub_SpeakCount_140_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SpeakCount_140_get() -> &'static i32 {
    &Stub_SpeakCount_140.get_or_init(|| unsafe { __static_init_Stub_SpeakCount_140() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SpeakCount_140_get_mut() -> &'static mut i32 {
    let cell = Stub_SpeakCount_140.get_or_init(|| unsafe { __static_init_Stub_SpeakCount_140() });
    &mut (*(cell as *const Stub_SpeakCount_140_SyncCell<i32> as *mut Stub_SpeakCount_140_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SpeakLast_141_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SpeakLast_141_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SpeakLast_141_SyncCell<T> {}
unsafe impl<T> Send for Stub_SpeakLast_141_SyncCell<T> {}

unsafe fn __static_init_Stub_SpeakLast_141() -> Stub_SpeakLast_141_SyncCell<i32> {
    Stub_SpeakLast_141_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_SpeakLast_141: std::sync::OnceLock<Stub_SpeakLast_141_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SpeakLast_141_get() -> &'static i32 {
    &Stub_SpeakLast_141.get_or_init(|| unsafe { __static_init_Stub_SpeakLast_141() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SpeakLast_141_get_mut() -> &'static mut i32 {
    let cell = Stub_SpeakLast_141.get_or_init(|| unsafe { __static_init_Stub_SpeakLast_141() });
    &mut (*(cell as *const Stub_SpeakLast_141_SyncCell<i32> as *mut Stub_SpeakLast_141_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_GlyphXCount_142_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_GlyphXCount_142_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_GlyphXCount_142_SyncCell<T> {}
unsafe impl<T> Send for Stub_GlyphXCount_142_SyncCell<T> {}

unsafe fn __static_init_Stub_GlyphXCount_142() -> Stub_GlyphXCount_142_SyncCell<i32> {
    Stub_GlyphXCount_142_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_GlyphXCount_142: std::sync::OnceLock<Stub_GlyphXCount_142_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_GlyphXCount_142_get() -> &'static i32 {
    &Stub_GlyphXCount_142.get_or_init(|| unsafe { __static_init_Stub_GlyphXCount_142() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_GlyphXCount_142_get_mut() -> &'static mut i32 {
    let cell = Stub_GlyphXCount_142.get_or_init(|| unsafe { __static_init_Stub_GlyphXCount_142() });
    &mut (*(cell as *const Stub_GlyphXCount_142_SyncCell<i32> as *mut Stub_GlyphXCount_142_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_GlyphXChecksum_143_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_GlyphXChecksum_143_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_GlyphXChecksum_143_SyncCell<T> {}
unsafe impl<T> Send for Stub_GlyphXChecksum_143_SyncCell<T> {}

unsafe fn __static_init_Stub_GlyphXChecksum_143() -> Stub_GlyphXChecksum_143_SyncCell<i32> {
    Stub_GlyphXChecksum_143_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_GlyphXChecksum_143: std::sync::OnceLock<Stub_GlyphXChecksum_143_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_GlyphXChecksum_143_get() -> &'static i32 {
    &Stub_GlyphXChecksum_143.get_or_init(|| unsafe { __static_init_Stub_GlyphXChecksum_143() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_GlyphXChecksum_143_get_mut() -> &'static mut i32 {
    let cell = Stub_GlyphXChecksum_143.get_or_init(|| unsafe { __static_init_Stub_GlyphXChecksum_143() });
    &mut (*(cell as *const Stub_GlyphXChecksum_143_SyncCell<i32> as *mut Stub_GlyphXChecksum_143_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_ChangeWindowCount_144_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_ChangeWindowCount_144_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_ChangeWindowCount_144_SyncCell<T> {}
unsafe impl<T> Send for Stub_ChangeWindowCount_144_SyncCell<T> {}

unsafe fn __static_init_Stub_ChangeWindowCount_144() -> Stub_ChangeWindowCount_144_SyncCell<i32> {
    Stub_ChangeWindowCount_144_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_ChangeWindowCount_144: std::sync::OnceLock<Stub_ChangeWindowCount_144_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_ChangeWindowCount_144_get() -> &'static i32 {
    &Stub_ChangeWindowCount_144.get_or_init(|| unsafe { __static_init_Stub_ChangeWindowCount_144() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_ChangeWindowCount_144_get_mut() -> &'static mut i32 {
    let cell = Stub_ChangeWindowCount_144.get_or_init(|| unsafe { __static_init_Stub_ChangeWindowCount_144() });
    &mut (*(cell as *const Stub_ChangeWindowCount_144_SyncCell<i32> as *mut Stub_ChangeWindowCount_144_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_ChangeWindowLast_145_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_ChangeWindowLast_145_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_ChangeWindowLast_145_SyncCell<T> {}
unsafe impl<T> Send for Stub_ChangeWindowLast_145_SyncCell<T> {}

unsafe fn __static_init_Stub_ChangeWindowLast_145() -> Stub_ChangeWindowLast_145_SyncCell<i32> {
    Stub_ChangeWindowLast_145_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_ChangeWindowLast_145: std::sync::OnceLock<Stub_ChangeWindowLast_145_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_ChangeWindowLast_145_get() -> &'static i32 {
    &Stub_ChangeWindowLast_145.get_or_init(|| unsafe { __static_init_Stub_ChangeWindowLast_145() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_ChangeWindowLast_145_get_mut() -> &'static mut i32 {
    let cell = Stub_ChangeWindowLast_145.get_or_init(|| unsafe { __static_init_Stub_ChangeWindowLast_145() });
    &mut (*(cell as *const Stub_ChangeWindowLast_145_SyncCell<i32> as *mut Stub_ChangeWindowLast_145_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_ResetTheaterCount_146_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_ResetTheaterCount_146_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_ResetTheaterCount_146_SyncCell<T> {}
unsafe impl<T> Send for Stub_ResetTheaterCount_146_SyncCell<T> {}

unsafe fn __static_init_Stub_ResetTheaterCount_146() -> Stub_ResetTheaterCount_146_SyncCell<i32> {
    Stub_ResetTheaterCount_146_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_ResetTheaterCount_146: std::sync::OnceLock<Stub_ResetTheaterCount_146_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_ResetTheaterCount_146_get() -> &'static i32 {
    &Stub_ResetTheaterCount_146.get_or_init(|| unsafe { __static_init_Stub_ResetTheaterCount_146() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_ResetTheaterCount_146_get_mut() -> &'static mut i32 {
    let cell = Stub_ResetTheaterCount_146.get_or_init(|| unsafe { __static_init_Stub_ResetTheaterCount_146() });
    &mut (*(cell as *const Stub_ResetTheaterCount_146_SyncCell<i32> as *mut Stub_ResetTheaterCount_146_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_PaletteBuildCount_147_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_PaletteBuildCount_147_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_PaletteBuildCount_147_SyncCell<T> {}
unsafe impl<T> Send for Stub_PaletteBuildCount_147_SyncCell<T> {}

unsafe fn __static_init_Stub_PaletteBuildCount_147() -> Stub_PaletteBuildCount_147_SyncCell<i32> {
    Stub_PaletteBuildCount_147_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_PaletteBuildCount_147: std::sync::OnceLock<Stub_PaletteBuildCount_147_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_PaletteBuildCount_147_get() -> &'static i32 {
    &Stub_PaletteBuildCount_147.get_or_init(|| unsafe { __static_init_Stub_PaletteBuildCount_147() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_PaletteBuildCount_147_get_mut() -> &'static mut i32 {
    let cell = Stub_PaletteBuildCount_147.get_or_init(|| unsafe { __static_init_Stub_PaletteBuildCount_147() });
    &mut (*(cell as *const Stub_PaletteBuildCount_147_SyncCell<i32> as *mut Stub_PaletteBuildCount_147_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_RetrieveCount_148_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_RetrieveCount_148_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_RetrieveCount_148_SyncCell<T> {}
unsafe impl<T> Send for Stub_RetrieveCount_148_SyncCell<T> {}

unsafe fn __static_init_Stub_RetrieveCount_148() -> Stub_RetrieveCount_148_SyncCell<i32> {
    Stub_RetrieveCount_148_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_RetrieveCount_148: std::sync::OnceLock<Stub_RetrieveCount_148_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_RetrieveCount_148_get() -> &'static i32 {
    &Stub_RetrieveCount_148.get_or_init(|| unsafe { __static_init_Stub_RetrieveCount_148() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_RetrieveCount_148_get_mut() -> &'static mut i32 {
    let cell = Stub_RetrieveCount_148.get_or_init(|| unsafe { __static_init_Stub_RetrieveCount_148() });
    &mut (*(cell as *const Stub_RetrieveCount_148_SyncCell<i32> as *mut Stub_RetrieveCount_148_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_LastRetrieveName_149_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_LastRetrieveName_149_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_LastRetrieveName_149_SyncCell<T> {}
unsafe impl<T> Send for Stub_LastRetrieveName_149_SyncCell<T> {}

unsafe fn __static_init_Stub_LastRetrieveName_149() -> Stub_LastRetrieveName_149_SyncCell<[c_char; 64]> {
    Stub_LastRetrieveName_149_SyncCell(unsafe {  [(0 as c_char); 64] 
    })
}

/// The static, initialised exactly once.
pub static Stub_LastRetrieveName_149: std::sync::OnceLock<Stub_LastRetrieveName_149_SyncCell<[c_char; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_LastRetrieveName_149_get() -> &'static [c_char; 64] {
    &Stub_LastRetrieveName_149.get_or_init(|| unsafe { __static_init_Stub_LastRetrieveName_149() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_LastRetrieveName_149_get_mut() -> &'static mut [c_char; 64] {
    let cell = Stub_LastRetrieveName_149.get_or_init(|| unsafe { __static_init_Stub_LastRetrieveName_149() });
    &mut (*(cell as *const Stub_LastRetrieveName_149_SyncCell<[c_char; 64]> as *mut Stub_LastRetrieveName_149_SyncCell<[c_char; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_LoadAllocCount_150_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_LoadAllocCount_150_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_LoadAllocCount_150_SyncCell<T> {}
unsafe impl<T> Send for Stub_LoadAllocCount_150_SyncCell<T> {}

unsafe fn __static_init_Stub_LoadAllocCount_150() -> Stub_LoadAllocCount_150_SyncCell<i32> {
    Stub_LoadAllocCount_150_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_LoadAllocCount_150: std::sync::OnceLock<Stub_LoadAllocCount_150_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_LoadAllocCount_150_get() -> &'static i32 {
    &Stub_LoadAllocCount_150.get_or_init(|| unsafe { __static_init_Stub_LoadAllocCount_150() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_LoadAllocCount_150_get_mut() -> &'static mut i32 {
    let cell = Stub_LoadAllocCount_150.get_or_init(|| unsafe { __static_init_Stub_LoadAllocCount_150() });
    &mut (*(cell as *const Stub_LoadAllocCount_150_SyncCell<i32> as *mut Stub_LoadAllocCount_150_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_FindOrMakeCount_151_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_FindOrMakeCount_151_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_FindOrMakeCount_151_SyncCell<T> {}
unsafe impl<T> Send for Stub_FindOrMakeCount_151_SyncCell<T> {}

unsafe fn __static_init_Stub_FindOrMakeCount_151() -> Stub_FindOrMakeCount_151_SyncCell<i32> {
    Stub_FindOrMakeCount_151_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_FindOrMakeCount_151: std::sync::OnceLock<Stub_FindOrMakeCount_151_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_FindOrMakeCount_151_get() -> &'static i32 {
    &Stub_FindOrMakeCount_151.get_or_init(|| unsafe { __static_init_Stub_FindOrMakeCount_151() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_FindOrMakeCount_151_get_mut() -> &'static mut i32 {
    let cell = Stub_FindOrMakeCount_151.get_or_init(|| unsafe { __static_init_Stub_FindOrMakeCount_151() });
    &mut (*(cell as *const Stub_FindOrMakeCount_151_SyncCell<i32> as *mut Stub_FindOrMakeCount_151_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_UnselectAllCount_152_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_UnselectAllCount_152_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_UnselectAllCount_152_SyncCell<T> {}
unsafe impl<T> Send for Stub_UnselectAllCount_152_SyncCell<T> {}

unsafe fn __static_init_Stub_UnselectAllCount_152() -> Stub_UnselectAllCount_152_SyncCell<i32> {
    Stub_UnselectAllCount_152_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_UnselectAllCount_152: std::sync::OnceLock<Stub_UnselectAllCount_152_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_UnselectAllCount_152_get() -> &'static i32 {
    &Stub_UnselectAllCount_152.get_or_init(|| unsafe { __static_init_Stub_UnselectAllCount_152() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_UnselectAllCount_152_get_mut() -> &'static mut i32 {
    let cell = Stub_UnselectAllCount_152.get_or_init(|| unsafe { __static_init_Stub_UnselectAllCount_152() });
    &mut (*(cell as *const Stub_UnselectAllCount_152_SyncCell<i32> as *mut Stub_UnselectAllCount_152_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_BenchCounts_153_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_BenchCounts_153_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_BenchCounts_153_SyncCell<T> {}
unsafe impl<T> Send for Stub_BenchCounts_153_SyncCell<T> {}

unsafe fn __static_init_Stub_BenchCounts_153() -> Stub_BenchCounts_153_SyncCell<[i32; 32]> {
    Stub_BenchCounts_153_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static Stub_BenchCounts_153: std::sync::OnceLock<Stub_BenchCounts_153_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_BenchCounts_153_get() -> &'static [i32; 32] {
    &Stub_BenchCounts_153.get_or_init(|| unsafe { __static_init_Stub_BenchCounts_153() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_BenchCounts_153_get_mut() -> &'static mut [i32; 32] {
    let cell = Stub_BenchCounts_153.get_or_init(|| unsafe { __static_init_Stub_BenchCounts_153() });
    &mut (*(cell as *const Stub_BenchCounts_153_SyncCell<[i32; 32]> as *mut Stub_BenchCounts_153_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_RandomIndex_154_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_RandomIndex_154_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_RandomIndex_154_SyncCell<T> {}
unsafe impl<T> Send for Stub_RandomIndex_154_SyncCell<T> {}

unsafe fn __static_init_Stub_RandomIndex_154() -> Stub_RandomIndex_154_SyncCell<i32> {
    Stub_RandomIndex_154_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_RandomIndex_154: std::sync::OnceLock<Stub_RandomIndex_154_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_RandomIndex_154_get() -> &'static i32 {
    &Stub_RandomIndex_154.get_or_init(|| unsafe { __static_init_Stub_RandomIndex_154() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_RandomIndex_154_get_mut() -> &'static mut i32 {
    let cell = Stub_RandomIndex_154.get_or_init(|| unsafe { __static_init_Stub_RandomIndex_154() });
    &mut (*(cell as *const Stub_RandomIndex_154_SyncCell<i32> as *mut Stub_RandomIndex_154_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_RandomValues_155_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_RandomValues_155_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_RandomValues_155_SyncCell<T> {}
unsafe impl<T> Send for Stub_RandomValues_155_SyncCell<T> {}

unsafe fn __static_init_Stub_RandomValues_155() -> Stub_RandomValues_155_SyncCell<[i32; 1024]> {
    Stub_RandomValues_155_SyncCell(unsafe {  [0_i32; 1024] 
    })
}

/// The static, initialised exactly once.
pub static Stub_RandomValues_155: std::sync::OnceLock<Stub_RandomValues_155_SyncCell<[i32; 1024]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_RandomValues_155_get() -> &'static [i32; 1024] {
    &Stub_RandomValues_155.get_or_init(|| unsafe { __static_init_Stub_RandomValues_155() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_RandomValues_155_get_mut() -> &'static mut [i32; 1024] {
    let cell = Stub_RandomValues_155.get_or_init(|| unsafe { __static_init_Stub_RandomValues_155() });
    &mut (*(cell as *const Stub_RandomValues_155_SyncCell<[i32; 1024]> as *mut Stub_RandomValues_155_SyncCell<[i32; 1024]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_RandomValueCount_156_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_RandomValueCount_156_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_RandomValueCount_156_SyncCell<T> {}
unsafe impl<T> Send for Stub_RandomValueCount_156_SyncCell<T> {}

unsafe fn __static_init_Stub_RandomValueCount_156() -> Stub_RandomValueCount_156_SyncCell<i32> {
    Stub_RandomValueCount_156_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_RandomValueCount_156: std::sync::OnceLock<Stub_RandomValueCount_156_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_RandomValueCount_156_get() -> &'static i32 {
    &Stub_RandomValueCount_156.get_or_init(|| unsafe { __static_init_Stub_RandomValueCount_156() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_RandomValueCount_156_get_mut() -> &'static mut i32 {
    let cell = Stub_RandomValueCount_156.get_or_init(|| unsafe { __static_init_Stub_RandomValueCount_156() });
    &mut (*(cell as *const Stub_RandomValueCount_156_SyncCell<i32> as *mut Stub_RandomValueCount_156_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_StringWidthPerChar_157_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_StringWidthPerChar_157_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_StringWidthPerChar_157_SyncCell<T> {}
unsafe impl<T> Send for Stub_StringWidthPerChar_157_SyncCell<T> {}

unsafe fn __static_init_Stub_StringWidthPerChar_157() -> Stub_StringWidthPerChar_157_SyncCell<i32> {
    Stub_StringWidthPerChar_157_SyncCell(unsafe {  8 
    })
}

/// The static, initialised exactly once.
pub static Stub_StringWidthPerChar_157: std::sync::OnceLock<Stub_StringWidthPerChar_157_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_StringWidthPerChar_157_get() -> &'static i32 {
    &Stub_StringWidthPerChar_157.get_or_init(|| unsafe { __static_init_Stub_StringWidthPerChar_157() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_StringWidthPerChar_157_get_mut() -> &'static mut i32 {
    let cell = Stub_StringWidthPerChar_157.get_or_init(|| unsafe { __static_init_Stub_StringWidthPerChar_157() });
    &mut (*(cell as *const Stub_StringWidthPerChar_157_SyncCell<i32> as *mut Stub_StringWidthPerChar_157_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_StringWidthOverride_158_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_StringWidthOverride_158_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_StringWidthOverride_158_SyncCell<T> {}
unsafe impl<T> Send for Stub_StringWidthOverride_158_SyncCell<T> {}

unsafe fn __static_init_Stub_StringWidthOverride_158() -> Stub_StringWidthOverride_158_SyncCell<i32> {
    Stub_StringWidthOverride_158_SyncCell(unsafe {  -1_i32 
    })
}

/// The static, initialised exactly once.
pub static Stub_StringWidthOverride_158: std::sync::OnceLock<Stub_StringWidthOverride_158_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_StringWidthOverride_158_get() -> &'static i32 {
    &Stub_StringWidthOverride_158.get_or_init(|| unsafe { __static_init_Stub_StringWidthOverride_158() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_StringWidthOverride_158_get_mut() -> &'static mut i32 {
    let cell = Stub_StringWidthOverride_158.get_or_init(|| unsafe { __static_init_Stub_StringWidthOverride_158() });
    &mut (*(cell as *const Stub_StringWidthOverride_158_SyncCell<i32> as *mut Stub_StringWidthOverride_158_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_DrawShapeCount_159_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_DrawShapeCount_159_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_DrawShapeCount_159_SyncCell<T> {}
unsafe impl<T> Send for Stub_DrawShapeCount_159_SyncCell<T> {}

unsafe fn __static_init_Stub_DrawShapeCount_159() -> Stub_DrawShapeCount_159_SyncCell<i32> {
    Stub_DrawShapeCount_159_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_DrawShapeCount_159: std::sync::OnceLock<Stub_DrawShapeCount_159_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_DrawShapeCount_159_get() -> &'static i32 {
    &Stub_DrawShapeCount_159.get_or_init(|| unsafe { __static_init_Stub_DrawShapeCount_159() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_DrawShapeCount_159_get_mut() -> &'static mut i32 {
    let cell = Stub_DrawShapeCount_159.get_or_init(|| unsafe { __static_init_Stub_DrawShapeCount_159() });
    &mut (*(cell as *const Stub_DrawShapeCount_159_SyncCell<i32> as *mut Stub_DrawShapeCount_159_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_DrawShapeLastNum_160_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_DrawShapeLastNum_160_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_DrawShapeLastNum_160_SyncCell<T> {}
unsafe impl<T> Send for Stub_DrawShapeLastNum_160_SyncCell<T> {}

unsafe fn __static_init_Stub_DrawShapeLastNum_160() -> Stub_DrawShapeLastNum_160_SyncCell<i32> {
    Stub_DrawShapeLastNum_160_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_DrawShapeLastNum_160: std::sync::OnceLock<Stub_DrawShapeLastNum_160_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_DrawShapeLastNum_160_get() -> &'static i32 {
    &Stub_DrawShapeLastNum_160.get_or_init(|| unsafe { __static_init_Stub_DrawShapeLastNum_160() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_DrawShapeLastNum_160_get_mut() -> &'static mut i32 {
    let cell = Stub_DrawShapeLastNum_160.get_or_init(|| unsafe { __static_init_Stub_DrawShapeLastNum_160() });
    &mut (*(cell as *const Stub_DrawShapeLastNum_160_SyncCell<i32> as *mut Stub_DrawShapeLastNum_160_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_DrawShapeLastX_161_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_DrawShapeLastX_161_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_DrawShapeLastX_161_SyncCell<T> {}
unsafe impl<T> Send for Stub_DrawShapeLastX_161_SyncCell<T> {}

unsafe fn __static_init_Stub_DrawShapeLastX_161() -> Stub_DrawShapeLastX_161_SyncCell<i32> {
    Stub_DrawShapeLastX_161_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_DrawShapeLastX_161: std::sync::OnceLock<Stub_DrawShapeLastX_161_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_DrawShapeLastX_161_get() -> &'static i32 {
    &Stub_DrawShapeLastX_161.get_or_init(|| unsafe { __static_init_Stub_DrawShapeLastX_161() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_DrawShapeLastX_161_get_mut() -> &'static mut i32 {
    let cell = Stub_DrawShapeLastX_161.get_or_init(|| unsafe { __static_init_Stub_DrawShapeLastX_161() });
    &mut (*(cell as *const Stub_DrawShapeLastX_161_SyncCell<i32> as *mut Stub_DrawShapeLastX_161_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_DrawShapeLastY_162_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_DrawShapeLastY_162_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_DrawShapeLastY_162_SyncCell<T> {}
unsafe impl<T> Send for Stub_DrawShapeLastY_162_SyncCell<T> {}

unsafe fn __static_init_Stub_DrawShapeLastY_162() -> Stub_DrawShapeLastY_162_SyncCell<i32> {
    Stub_DrawShapeLastY_162_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_DrawShapeLastY_162: std::sync::OnceLock<Stub_DrawShapeLastY_162_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_DrawShapeLastY_162_get() -> &'static i32 {
    &Stub_DrawShapeLastY_162.get_or_init(|| unsafe { __static_init_Stub_DrawShapeLastY_162() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_DrawShapeLastY_162_get_mut() -> &'static mut i32 {
    let cell = Stub_DrawShapeLastY_162.get_or_init(|| unsafe { __static_init_Stub_DrawShapeLastY_162() });
    &mut (*(cell as *const Stub_DrawShapeLastY_162_SyncCell<i32> as *mut Stub_DrawShapeLastY_162_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_DrawShapeLastWindow_163_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_DrawShapeLastWindow_163_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_DrawShapeLastWindow_163_SyncCell<T> {}
unsafe impl<T> Send for Stub_DrawShapeLastWindow_163_SyncCell<T> {}

unsafe fn __static_init_Stub_DrawShapeLastWindow_163() -> Stub_DrawShapeLastWindow_163_SyncCell<i32> {
    Stub_DrawShapeLastWindow_163_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_DrawShapeLastWindow_163: std::sync::OnceLock<Stub_DrawShapeLastWindow_163_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_DrawShapeLastWindow_163_get() -> &'static i32 {
    &Stub_DrawShapeLastWindow_163.get_or_init(|| unsafe { __static_init_Stub_DrawShapeLastWindow_163() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_DrawShapeLastWindow_163_get_mut() -> &'static mut i32 {
    let cell = Stub_DrawShapeLastWindow_163.get_or_init(|| unsafe { __static_init_Stub_DrawShapeLastWindow_163() });
    &mut (*(cell as *const Stub_DrawShapeLastWindow_163_SyncCell<i32> as *mut Stub_DrawShapeLastWindow_163_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_DrawShapeLastFlags_164_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_DrawShapeLastFlags_164_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_DrawShapeLastFlags_164_SyncCell<T> {}
unsafe impl<T> Send for Stub_DrawShapeLastFlags_164_SyncCell<T> {}

unsafe fn __static_init_Stub_DrawShapeLastFlags_164() -> Stub_DrawShapeLastFlags_164_SyncCell<i32> {
    Stub_DrawShapeLastFlags_164_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_DrawShapeLastFlags_164: std::sync::OnceLock<Stub_DrawShapeLastFlags_164_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_DrawShapeLastFlags_164_get() -> &'static i32 {
    &Stub_DrawShapeLastFlags_164.get_or_init(|| unsafe { __static_init_Stub_DrawShapeLastFlags_164() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_DrawShapeLastFlags_164_get_mut() -> &'static mut i32 {
    let cell = Stub_DrawShapeLastFlags_164.get_or_init(|| unsafe { __static_init_Stub_DrawShapeLastFlags_164() });
    &mut (*(cell as *const Stub_DrawShapeLastFlags_164_SyncCell<i32> as *mut Stub_DrawShapeLastFlags_164_SyncCell<i32>)).0
}
pub unsafe fn Random_Pick_165(mut low: i32, mut high: i32) -> i32 {
    let mut value: i32 = low;
    if ((*Stub_RandomIndex_154_get_mut())
        < (*Stub_RandomValueCount_156_get_mut()))
    {
        value = (*Stub_RandomValues_155_get_mut())
            [((*Stub_RandomIndex_154_get_mut()).postfix_inc())
                as usize];
    }
    if ((value) < (low)) {
        value = low;
    }
    if ((value) > (high)) {
        value = high;
    }
    return value;
}
pub unsafe fn Stub_Set_Random_Values_166(mut values: *const i32, mut count: i32) {
    (*Stub_RandomValueCount_156_get_mut()) =
        if ((count) > (1024)) { 1024 } else { count };
    {
        let mut i: i32 = 0;
        'loop_: while ((i)
            < (*Stub_RandomValueCount_156_get_mut()))
        {
            'for_body: {
                (*Stub_RandomValues_155_get_mut())
                    [(i) as usize] = (*values.offset((i) as isize));
            }
            i.postfix_inc();
        }
    }
    (*Stub_RandomIndex_154_get_mut()) = 0;
}
pub unsafe fn Stub_Random_Queue_Count_167() -> i32 {
    return (*Stub_RandomValueCount_156_get_mut());
}
pub unsafe fn Confine_Rect_168(
    mut x: *mut i32,
    mut y: *mut i32,
    mut w: i32,
    mut h: i32,
    mut width: i32,
    mut height: i32,
) -> i32 {
    let mut shifted: i32 = 0;
    if (!(!(x).is_null())) || (!(!(y).is_null())) {
        return 0;
    }
    if ((*x) < (0)) {
        (*x) = 0;
        shifted = 1;
    }
    if ((*y) < (0)) {
        (*y) = 0;
        shifted = 1;
    }
    if (((*x) + (w)) > (width)) {
        (*x) = ((width) - (w));
        shifted = 1;
    }
    if (((*y) + (h)) > (height)) {
        (*y) = ((height) - (h));
        shifted = 1;
    }
    if ((*x) < (0)) {
        (*x) = 0;
        shifted = 1;
    }
    if ((*y) < (0)) {
        (*y) = 0;
        shifted = 1;
    }
    return shifted;
}
pub unsafe fn Clip_Rect_169(
    mut x: *mut i32,
    mut y: *mut i32,
    mut w: *mut i32,
    mut h: *mut i32,
    mut width: i32,
    mut height: i32,
) -> i32 {
    if (((!(!(x).is_null())) || (!(!(y).is_null()))) || (!(!(w).is_null()))) || (!(!(h).is_null()))
    {
        return -1_i32;
    }
    if ((*x) >= (width)) || ((*y) >= (height)) {
        return -1_i32;
    }
    if ((*x) < (0)) {
        (*w) += (*x);
        (*x) = 0;
    }
    if ((*y) < (0)) {
        (*h) += (*y);
        (*y) = 0;
    }
    if (((*x) + (*w)) > (width)) {
        (*w) = ((width) - (*x));
    }
    if (((*y) + (*h)) > (height)) {
        (*h) = ((height) - (*y));
    }
    if ((*w) < (0)) {
        (*w) = 0;
    }
    if ((*h) < (0)) {
        (*h) = 0;
    }
    return 0;
}
pub unsafe fn Move_Point_170(mut x: *mut i16, mut y: *mut i16, mut dir: DirType, mut distance: u16) {
    (*x) = ((((*x) as i32)
        + ((((((*CosTable_171_get_mut())[(dir as u8) as usize]
            as i8) as i32)
            * (distance as i32))
            * (2))
            / (256))) as i16);
    (*y) = ((((*y) as i32)
        - ((((((*SinTable_172_get_mut())[(dir as u8) as usize]
            as i8) as i32)
            * (distance as i32))
            * (2))
            / (256))) as i16);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CosTable_171_SyncCell<T>(T);
impl<T> std::ops::Deref for CosTable_171_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CosTable_171_SyncCell<T> {}
unsafe impl<T> Send for CosTable_171_SyncCell<T> {}

unsafe fn __static_init_CosTable_171() -> CosTable_171_SyncCell<[u8; 256]> {
    CosTable_171_SyncCell(unsafe { 
    [
        0_u8, 3_u8, 6_u8, 9_u8, 12_u8, 15_u8, 18_u8, 21_u8, 24_u8, 27_u8, 30_u8, 33_u8, 36_u8,
        39_u8, 42_u8, 45_u8, 48_u8, 51_u8, 54_u8, 57_u8, 59_u8, 62_u8, 65_u8, 67_u8, 70_u8, 73_u8,
        75_u8, 78_u8, 80_u8, 82_u8, 85_u8, 87_u8, 89_u8, 91_u8, 94_u8, 96_u8, 98_u8, 100_u8,
        101_u8, 103_u8, 105_u8, 107_u8, 108_u8, 110_u8, 111_u8, 113_u8, 114_u8, 116_u8, 117_u8,
        118_u8, 119_u8, 120_u8, 121_u8, 122_u8, 123_u8, 123_u8, 124_u8, 125_u8, 125_u8, 126_u8,
        126_u8, 126_u8, 126_u8, 126_u8, 127_u8, 126_u8, 126_u8, 126_u8, 126_u8, 126_u8, 125_u8,
        125_u8, 124_u8, 123_u8, 123_u8, 122_u8, 121_u8, 120_u8, 119_u8, 118_u8, 117_u8, 116_u8,
        114_u8, 113_u8, 112_u8, 110_u8, 108_u8, 107_u8, 105_u8, 103_u8, 102_u8, 100_u8, 98_u8,
        96_u8, 94_u8, 91_u8, 89_u8, 87_u8, 85_u8, 82_u8, 80_u8, 78_u8, 75_u8, 73_u8, 70_u8, 67_u8,
        65_u8, 62_u8, 59_u8, 57_u8, 54_u8, 51_u8, 48_u8, 45_u8, 42_u8, 39_u8, 36_u8, 33_u8, 30_u8,
        27_u8, 24_u8, 21_u8, 18_u8, 15_u8, 12_u8, 9_u8, 6_u8, 3_u8, 0_u8, 253_u8, 250_u8, 247_u8,
        244_u8, 241_u8, 238_u8, 235_u8, 232_u8, 229_u8, 226_u8, 223_u8, 220_u8, 217_u8, 214_u8,
        211_u8, 208_u8, 205_u8, 202_u8, 199_u8, 197_u8, 194_u8, 191_u8, 189_u8, 186_u8, 183_u8,
        181_u8, 178_u8, 176_u8, 174_u8, 171_u8, 169_u8, 167_u8, 165_u8, 162_u8, 160_u8, 158_u8,
        156_u8, 154_u8, 153_u8, 151_u8, 149_u8, 148_u8, 146_u8, 145_u8, 143_u8, 142_u8, 140_u8,
        139_u8, 138_u8, 137_u8, 136_u8, 135_u8, 134_u8, 133_u8, 133_u8, 132_u8, 131_u8, 131_u8,
        130_u8, 130_u8, 130_u8, 130_u8, 130_u8, 130_u8, 130_u8, 130_u8, 130_u8, 130_u8, 130_u8,
        131_u8, 131_u8, 132_u8, 133_u8, 133_u8, 134_u8, 135_u8, 136_u8, 137_u8, 138_u8, 139_u8,
        140_u8, 142_u8, 143_u8, 144_u8, 146_u8, 148_u8, 149_u8, 151_u8, 153_u8, 154_u8, 156_u8,
        158_u8, 160_u8, 162_u8, 165_u8, 167_u8, 169_u8, 171_u8, 174_u8, 176_u8, 178_u8, 181_u8,
        183_u8, 186_u8, 189_u8, 191_u8, 194_u8, 197_u8, 199_u8, 202_u8, 205_u8, 208_u8, 211_u8,
        214_u8, 217_u8, 220_u8, 223_u8, 226_u8, 229_u8, 232_u8, 235_u8, 238_u8, 241_u8, 244_u8,
        247_u8, 250_u8, 253_u8,
    ]

    })
}

/// The static, initialised exactly once.
pub static CosTable_171: std::sync::OnceLock<CosTable_171_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CosTable_171_get() -> &'static [u8; 256] {
    &CosTable_171.get_or_init(|| unsafe { __static_init_CosTable_171() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CosTable_171_get_mut() -> &'static mut [u8; 256] {
    let cell = CosTable_171.get_or_init(|| unsafe { __static_init_CosTable_171() });
    &mut (*(cell as *const CosTable_171_SyncCell<[u8; 256]> as *mut CosTable_171_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SinTable_172_SyncCell<T>(T);
impl<T> std::ops::Deref for SinTable_172_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SinTable_172_SyncCell<T> {}
unsafe impl<T> Send for SinTable_172_SyncCell<T> {}

unsafe fn __static_init_SinTable_172() -> SinTable_172_SyncCell<[u8; 256]> {
    SinTable_172_SyncCell(unsafe { 
    [
        127_u8, 126_u8, 126_u8, 126_u8, 126_u8, 126_u8, 125_u8, 125_u8, 124_u8, 123_u8, 123_u8,
        122_u8, 121_u8, 120_u8, 119_u8, 118_u8, 117_u8, 116_u8, 114_u8, 113_u8, 112_u8, 110_u8,
        108_u8, 107_u8, 105_u8, 103_u8, 102_u8, 100_u8, 98_u8, 96_u8, 94_u8, 91_u8, 89_u8, 87_u8,
        85_u8, 82_u8, 80_u8, 78_u8, 75_u8, 73_u8, 70_u8, 67_u8, 65_u8, 62_u8, 59_u8, 57_u8, 54_u8,
        51_u8, 48_u8, 45_u8, 42_u8, 39_u8, 36_u8, 33_u8, 30_u8, 27_u8, 24_u8, 21_u8, 18_u8, 15_u8,
        12_u8, 9_u8, 6_u8, 3_u8, 0_u8, 253_u8, 250_u8, 247_u8, 244_u8, 241_u8, 238_u8, 235_u8,
        232_u8, 229_u8, 226_u8, 223_u8, 220_u8, 217_u8, 214_u8, 211_u8, 208_u8, 205_u8, 202_u8,
        199_u8, 197_u8, 194_u8, 191_u8, 189_u8, 186_u8, 183_u8, 181_u8, 178_u8, 176_u8, 174_u8,
        171_u8, 169_u8, 167_u8, 165_u8, 162_u8, 160_u8, 158_u8, 156_u8, 154_u8, 153_u8, 151_u8,
        149_u8, 148_u8, 146_u8, 145_u8, 143_u8, 142_u8, 140_u8, 139_u8, 138_u8, 137_u8, 136_u8,
        135_u8, 134_u8, 133_u8, 133_u8, 132_u8, 131_u8, 131_u8, 130_u8, 130_u8, 130_u8, 130_u8,
        130_u8, 130_u8, 130_u8, 130_u8, 130_u8, 130_u8, 130_u8, 131_u8, 131_u8, 132_u8, 133_u8,
        133_u8, 134_u8, 135_u8, 136_u8, 137_u8, 138_u8, 139_u8, 140_u8, 142_u8, 143_u8, 144_u8,
        146_u8, 148_u8, 149_u8, 151_u8, 153_u8, 154_u8, 156_u8, 158_u8, 160_u8, 162_u8, 165_u8,
        167_u8, 169_u8, 171_u8, 174_u8, 176_u8, 178_u8, 181_u8, 183_u8, 186_u8, 189_u8, 191_u8,
        194_u8, 197_u8, 199_u8, 202_u8, 205_u8, 208_u8, 211_u8, 214_u8, 217_u8, 220_u8, 223_u8,
        226_u8, 229_u8, 232_u8, 235_u8, 238_u8, 241_u8, 244_u8, 247_u8, 250_u8, 253_u8, 0_u8, 3_u8,
        6_u8, 9_u8, 12_u8, 15_u8, 18_u8, 21_u8, 24_u8, 27_u8, 30_u8, 33_u8, 36_u8, 39_u8, 42_u8,
        45_u8, 48_u8, 51_u8, 54_u8, 57_u8, 59_u8, 62_u8, 65_u8, 67_u8, 70_u8, 73_u8, 75_u8, 78_u8,
        80_u8, 82_u8, 85_u8, 87_u8, 89_u8, 91_u8, 94_u8, 96_u8, 98_u8, 100_u8, 101_u8, 103_u8,
        105_u8, 107_u8, 108_u8, 110_u8, 111_u8, 113_u8, 114_u8, 116_u8, 117_u8, 118_u8, 119_u8,
        120_u8, 121_u8, 122_u8, 123_u8, 123_u8, 124_u8, 125_u8, 125_u8, 126_u8, 126_u8, 126_u8,
        126_u8, 126_u8,
    ]

    })
}

/// The static, initialised exactly once.
pub static SinTable_172: std::sync::OnceLock<SinTable_172_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SinTable_172_get() -> &'static [u8; 256] {
    &SinTable_172.get_or_init(|| unsafe { __static_init_SinTable_172() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SinTable_172_get_mut() -> &'static mut [u8; 256] {
    let cell = SinTable_172.get_or_init(|| unsafe { __static_init_SinTable_172() });
    &mut (*(cell as *const SinTable_172_SyncCell<[u8; 256]> as *mut SinTable_172_SyncCell<[u8; 256]>)).0
}
pub unsafe fn Coord_Move_173(mut start: u32, mut dir: DirType, mut distance: u16) -> u32 {
    let mut x: i16 = ((unsafe { Coord_X_32(start) }) as i16);
    let mut y: i16 = ((unsafe { Coord_Y_33(start) }) as i16);
    (unsafe { Move_Point_170(&mut x, &mut y, dir, distance) });
    return (unsafe { XY_Coord_31((x as u16), (y as u16)) });
}
pub unsafe fn String_Pixel_Width_174(mut text: *const c_char) -> i32 {
    if ((*Stub_StringWidthOverride_158_get_mut()) >= (0)) {
        return (*Stub_StringWidthOverride_158_get_mut());
    }
    if !(!(text).is_null()) {
        return 0;
    }
    let mut len: i32 = 0;
    'loop_: while ((*text.offset((len) as isize)) != 0) {
        len.postfix_inc();
    }
    return ((len) * (*Stub_StringWidthPerChar_157_get_mut()));
}
pub unsafe fn Get_Mouse_X_175() -> i32 {
    return (*Stub_MouseX_99_get_mut());
}
pub unsafe fn Get_Mouse_Y_176() -> i32 {
    return (*Stub_MouseY_100_get_mut());
}
pub unsafe fn Hide_Mouse_177() {
    (*Stub_HideMouseCount_138_get_mut()).postfix_inc();
}
pub unsafe fn Show_Mouse_178() {
    (*Stub_ShowMouseCount_139_get_mut()).postfix_inc();
}
pub unsafe fn BStart_179(mut bench: BenchType) {
    if ((bench as i32) >= (0)) && ((bench as i32) < (BenchType_BENCH_COUNT as i32)) {
        (*Stub_BenchCounts_153_get_mut())
            [(bench as i32) as usize]
            .postfix_inc();
    }
}
pub unsafe fn BEnd_180(mut bench: BenchType) {
    if ((bench as i32) >= (0)) && ((bench as i32) < (BenchType_BENCH_COUNT as i32)) {
        (*Stub_BenchCounts_153_get_mut())
            [(bench as i32) as usize]
            .postfix_inc();
    }
}
pub unsafe fn Speak_181(mut voc: i32) {
    (*Stub_SpeakCount_140_get_mut()).postfix_inc();
    (*Stub_SpeakLast_141_get_mut()) = (voc as i32);
}
pub unsafe fn GlyphX_Debug_Print_182(mut text: *const c_char) {
    (*Stub_GlyphXCount_142_get_mut()).postfix_inc();
    if !(text).is_null() {
        {
            let mut p: *const c_char = text;
            'loop_: while ((*p) != 0) {
                'for_body: {
                    (*Stub_GlyphXChecksum_143_get_mut()) =
                        (((*Stub_GlyphXChecksum_143_get_mut()) * (31))
                            + (((*p) as u8) as i32));
                }
                p.postfix_inc();
            }
        }
    }
}
pub unsafe fn DLL_Export_Get_Input_Key_State_183(mut key: KeyNumType) -> bool {
    return ((*Stub_ShiftDown_101_get_mut()) != (0));
}
pub unsafe fn As_Target_184(mut cell: i16) -> i64 {
    return (((1073741824_i64) + ((cell as u16) as i64)) as i64);
}
pub unsafe fn Target_Legal_185(mut target: i64) -> bool {
    return ((*Stub_TargetLegalFlag_102_get_mut()) != (0))
        && ((target) != (0_i64));
}
pub unsafe fn TargetClass_186(mut object: *const ObjectClass) -> i64 {
    return if !(object).is_null() {
        (unsafe { ObjectClass::As_Target(&raw const (*(object as *const ObjectClass))) })
    } else {
        0_i64
    };
}
pub unsafe fn CC_Draw_Shape_187(
    mut shapes: *const c_void,
    mut shapenum: i32,
    mut x: i32,
    mut y: i32,
    mut window: WindowNumberType,
    mut flags: i32,
    mut fading: *const c_void,
    mut ghost: *const c_void,
) {
    (*Stub_DrawShapeCount_159_get_mut()).postfix_inc();
    (*Stub_DrawShapeLastNum_160_get_mut()) = shapenum;
    (*Stub_DrawShapeLastX_161_get_mut()) = x;
    (*Stub_DrawShapeLastY_162_get_mut()) = y;
    (*Stub_DrawShapeLastWindow_163_get_mut()) =
        (window as i32);
    (*Stub_DrawShapeLastFlags_164_get_mut()) = flags;
}
pub unsafe fn Target_Legal_Object_188(mut object: *const ObjectClass) -> bool {
    return (!(object).is_null())
        && (unsafe {
            Target_Legal_185((unsafe { ObjectClass::As_Target(&raw const (*(object as *const ObjectClass))) }))
        });
}
pub unsafe fn As_Object_189(mut target: i64) -> *mut ObjectClass {
    if ((target) == (0_i64)) {
        return std::ptr::null_mut();
    }
    return (*Stub_AsObjectPtr_103_get_mut());
}
impl Pipe {
    pub unsafe fn Put(this: *mut Self, mut source: *const c_void, mut size: i32) -> i32 {
        if ((size) < (0)) {
            size = 0;
        }
        if ((((*this).Length) + (size)) > (::std::mem::size_of::<[u8; 65536]>() as i32)) {
            size = ((::std::mem::size_of::<[u8; 65536]>() as i32) - ((*this).Length));
        }
        if ((size) > (0)) && (!(source).is_null()) {
            {
                let mut __tmp_10 = {
                    ((*this)
                        .Buffer
                        .as_mut_ptr()
                        .offset(((*this).Length) as isize)
                        as *mut c_void)
                };
                let mut __tmp_11 = { (size as usize) };
                if __tmp_11 != 0 {
                    ::std::ptr::copy_nonoverlapping(source, __tmp_10, __tmp_11)
                }
                __tmp_10
            };
        }
        (*this).Length += size;
        return size;
    }
}
impl Straw {
    pub unsafe fn Get(this: *mut Self, mut dest: *mut c_void, mut size: i32) -> i32 {
        let mut avail: i32 = (((*this).Length) - ((*this).Pos));
        let mut n: i32 = if ((size) < (avail)) { size } else { avail };
        if ((n) < (0)) {
            n = 0;
        }
        if ((n) > (0)) && (!(dest).is_null()) {
            {
                let mut __tmp_12 = {
                    ((*this).Buffer.as_mut_ptr().offset(((*this).Pos) as isize)
                        as *const c_void)
                };
                let mut __tmp_13 = { (n as usize) };
                if __tmp_13 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_12, dest, __tmp_13)
                }
                dest
            };
        }
        (*this).Pos += n;
        return n;
    }
}
pub unsafe fn Note_Type_Init_190(mut index: i32, mut theater: TheaterType) {
    (*Stub_TypeInitCount_104_get_mut()).postfix_inc();
    if ((index) >= (0)) && ((index) < (16)) {
        (*Stub_TypeInitLast_137_get_mut())[(index) as usize] =
            (theater as i32);
    }
}
impl BuildingTypeClass {
    pub unsafe fn Init(mut theater: TheaterType) {
        (unsafe { Note_Type_Init_190(0, theater) });
    }
}
impl UnitTypeClass {
    pub unsafe fn Init(mut theater: TheaterType) {
        (unsafe { Note_Type_Init_190(1, theater) });
    }
}
impl InfantryTypeClass {
    pub unsafe fn Init(mut theater: TheaterType) {
        (unsafe { Note_Type_Init_190(2, theater) });
    }
}
impl AircraftTypeClass {
    pub unsafe fn Init(mut theater: TheaterType) {
        (unsafe { Note_Type_Init_190(3, theater) });
    }
}
impl VesselTypeClass {
    pub unsafe fn Init(mut theater: TheaterType) {
        (unsafe { Note_Type_Init_190(4, theater) });
    }
}
impl TerrainTypeClass {
    pub unsafe fn Init(mut theater: TheaterType) {
        (unsafe { Note_Type_Init_190(5, theater) });
    }
}
impl BulletTypeClass {
    pub unsafe fn Init(mut theater: TheaterType) {
        (unsafe { Note_Type_Init_190(6, theater) });
    }
}
impl AnimTypeClass {
    pub unsafe fn Init(mut theater: TheaterType) {
        (unsafe { Note_Type_Init_190(7, theater) });
    }
}
impl TemplateTypeClass {
pub unsafe fn Init(mut theater: TheaterType) {
        (unsafe { Note_Type_Init_190(8, theater) });
    }
pub unsafe fn As_Reference(mut type_: TemplateType) -> *const TemplateTypeClass {
        return &(*TemplateStubTable_191_get_mut())
            [((type_ as u32) & (511_u32)) as usize];
    }
}
impl OverlayTypeClass {
pub unsafe fn Init(mut theater: TheaterType) {
        (unsafe { Note_Type_Init_190(9, theater) });
    }
pub unsafe fn As_Reference(mut type_: OverlayType) -> *const OverlayTypeClass {
        return &(*OverlayStubTable_192_get_mut())
            [(((type_ as i32) + (1)) & (63)) as usize];
    }
}
impl SmudgeTypeClass {
pub unsafe fn Init(mut theater: TheaterType) {
        (unsafe { Note_Type_Init_190(10, theater) });
    }
pub unsafe fn As_Reference(mut type_: SmudgeType) -> *const SmudgeTypeClass {
        return &(*SmudgeStubTable_193_get_mut())
            [(((type_ as i32) + (1)) & (63)) as usize];
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TemplateStubTable_191_SyncCell<T>(T);
impl<T> std::ops::Deref for TemplateStubTable_191_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TemplateStubTable_191_SyncCell<T> {}
unsafe impl<T> Send for TemplateStubTable_191_SyncCell<T> {}

unsafe fn __static_init_TemplateStubTable_191() -> TemplateStubTable_191_SyncCell<[TemplateTypeClass; 512]> {
    TemplateStubTable_191_SyncCell(unsafe { 
        std::array::from_fn::<_, 512, _>(|_| {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static TemplateStubTable_191: std::sync::OnceLock<TemplateStubTable_191_SyncCell<[TemplateTypeClass; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TemplateStubTable_191_get() -> &'static [TemplateTypeClass; 512] {
    &TemplateStubTable_191.get_or_init(|| unsafe { __static_init_TemplateStubTable_191() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TemplateStubTable_191_get_mut() -> &'static mut [TemplateTypeClass; 512] {
    let cell = TemplateStubTable_191.get_or_init(|| unsafe { __static_init_TemplateStubTable_191() });
    &mut (*(cell as *const TemplateStubTable_191_SyncCell<[TemplateTypeClass; 512]> as *mut TemplateStubTable_191_SyncCell<[TemplateTypeClass; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OverlayStubTable_192_SyncCell<T>(T);
impl<T> std::ops::Deref for OverlayStubTable_192_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OverlayStubTable_192_SyncCell<T> {}
unsafe impl<T> Send for OverlayStubTable_192_SyncCell<T> {}

unsafe fn __static_init_OverlayStubTable_192() -> OverlayStubTable_192_SyncCell<[OverlayTypeClass; 64]> {
    OverlayStubTable_192_SyncCell(unsafe { 
        std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static OverlayStubTable_192: std::sync::OnceLock<OverlayStubTable_192_SyncCell<[OverlayTypeClass; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OverlayStubTable_192_get() -> &'static [OverlayTypeClass; 64] {
    &OverlayStubTable_192.get_or_init(|| unsafe { __static_init_OverlayStubTable_192() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OverlayStubTable_192_get_mut() -> &'static mut [OverlayTypeClass; 64] {
    let cell = OverlayStubTable_192.get_or_init(|| unsafe { __static_init_OverlayStubTable_192() });
    &mut (*(cell as *const OverlayStubTable_192_SyncCell<[OverlayTypeClass; 64]> as *mut OverlayStubTable_192_SyncCell<[OverlayTypeClass; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SmudgeStubTable_193_SyncCell<T>(T);
impl<T> std::ops::Deref for SmudgeStubTable_193_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SmudgeStubTable_193_SyncCell<T> {}
unsafe impl<T> Send for SmudgeStubTable_193_SyncCell<T> {}

unsafe fn __static_init_SmudgeStubTable_193() -> SmudgeStubTable_193_SyncCell<[SmudgeTypeClass; 64]> {
    SmudgeStubTable_193_SyncCell(unsafe { 
        std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: SmudgeTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static SmudgeStubTable_193: std::sync::OnceLock<SmudgeStubTable_193_SyncCell<[SmudgeTypeClass; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SmudgeStubTable_193_get() -> &'static [SmudgeTypeClass; 64] {
    &SmudgeStubTable_193.get_or_init(|| unsafe { __static_init_SmudgeStubTable_193() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SmudgeStubTable_193_get_mut() -> &'static mut [SmudgeTypeClass; 64] {
    let cell = SmudgeStubTable_193.get_or_init(|| unsafe { __static_init_SmudgeStubTable_193() });
    &mut (*(cell as *const SmudgeStubTable_193_SyncCell<[SmudgeTypeClass; 64]> as *mut SmudgeStubTable_193_SyncCell<[SmudgeTypeClass; 64]>)).0
}

pub unsafe fn Stub_Set_Smudge_Bib_194(mut type_: i32, mut bib: i32) {
    (*SmudgeStubTable_193_get_mut())
        [(((type_) + (1)) & (63)) as usize]
        .IsBib = ((bib) != (0));
}
pub unsafe fn Stub_Set_Overlay_Wall_195(mut type_: i32, mut wall: i32) {
    (*OverlayStubTable_192_get_mut())
        [(((type_) + (1)) & (63)) as usize]
        .IsWall = ((wall) != (0));
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseTypeTable_56_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseTypeTable_56_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseTypeTable_56_SyncCell<T> {}
unsafe impl<T> Send for HouseTypeTable_56_SyncCell<T> {}

unsafe fn __static_init_HouseTypeTable_56() -> HouseTypeTable_56_SyncCell<[HouseTypeClass; 32]> {
    HouseTypeTable_56_SyncCell(unsafe { 
        std::array::from_fn::<_, 32, _>(|_| {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static HouseTypeTable_56: std::sync::OnceLock<HouseTypeTable_56_SyncCell<[HouseTypeClass; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseTypeTable_56_get() -> &'static [HouseTypeClass; 32] {
    &HouseTypeTable_56.get_or_init(|| unsafe { __static_init_HouseTypeTable_56() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseTypeTable_56_get_mut() -> &'static mut [HouseTypeClass; 32] {
    let cell = HouseTypeTable_56.get_or_init(|| unsafe { __static_init_HouseTypeTable_56() });
    &mut (*(cell as *const HouseTypeTable_56_SyncCell<[HouseTypeClass; 32]> as *mut HouseTypeTable_56_SyncCell<[HouseTypeClass; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseTable_196_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseTable_196_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseTable_196_SyncCell<T> {}
unsafe impl<T> Send for HouseTable_196_SyncCell<T> {}

unsafe fn __static_init_HouseTable_196() -> HouseTable_196_SyncCell<[HouseClass; 32]> {
    HouseTable_196_SyncCell(unsafe { 
        std::array::from_fn::<_, 32, _>(|_| {
            let mut __v: HouseClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static HouseTable_196: std::sync::OnceLock<HouseTable_196_SyncCell<[HouseClass; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseTable_196_get() -> &'static [HouseClass; 32] {
    &HouseTable_196.get_or_init(|| unsafe { __static_init_HouseTable_196() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseTable_196_get_mut() -> &'static mut [HouseClass; 32] {
    let cell = HouseTable_196.get_or_init(|| unsafe { __static_init_HouseTable_196() });
    &mut (*(cell as *const HouseTable_196_SyncCell<[HouseClass; 32]> as *mut HouseTable_196_SyncCell<[HouseClass; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseInitFlag_197_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseInitFlag_197_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseInitFlag_197_SyncCell<T> {}
unsafe impl<T> Send for HouseInitFlag_197_SyncCell<T> {}

unsafe fn __static_init_HouseInitFlag_197() -> HouseInitFlag_197_SyncCell<[bool; 32]> {
    HouseInitFlag_197_SyncCell(unsafe {  [false; 32] 
    })
}

/// The static, initialised exactly once.
pub static HouseInitFlag_197: std::sync::OnceLock<HouseInitFlag_197_SyncCell<[bool; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseInitFlag_197_get() -> &'static [bool; 32] {
    &HouseInitFlag_197.get_or_init(|| unsafe { __static_init_HouseInitFlag_197() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseInitFlag_197_get_mut() -> &'static mut [bool; 32] {
    let cell = HouseInitFlag_197.get_or_init(|| unsafe { __static_init_HouseInitFlag_197() });
    &mut (*(cell as *const HouseInitFlag_197_SyncCell<[bool; 32]> as *mut HouseInitFlag_197_SyncCell<[bool; 32]>)).0
}
impl HouseClass {
pub unsafe fn Stub_Set_House(this: *mut Self, mut house: HousesType) {
        let mut idx: i32 = ((house as i32) + (1));
        if ((idx) < (0)) || ((idx) >= (32)) {
            idx = 0;
        }
        (*this).Class = (&mut (*HouseTypeTable_56_get_mut())
            [(idx) as usize] as *mut HouseTypeClass);
        (*HouseTypeTable_56_get_mut())[(idx) as usize].House =
            house;
        (*this).Id = idx;
    }
pub unsafe fn Stub_Make_House(mut house: HousesType) -> *mut HouseClass {
        let mut idx: i32 = ((house as i32) + (1));
        if ((idx) < (0)) || ((idx) >= (32)) {
            return std::ptr::null_mut();
        }
        if !((*HouseInitFlag_197_get_mut())[(idx) as usize]) {
            (unsafe {
                HouseClass::Stub_Set_House(
                    &raw mut (*HouseTable_196_get_mut())
                        [(idx) as usize],
                    house,
                )
            });
            (*HouseInitFlag_197_get_mut())[(idx) as usize] =
                true;
        }
        return (&mut (*HouseTable_196_get_mut())
            [(idx) as usize] as *mut HouseClass);
    }
pub unsafe fn As_Pointer(mut house: HousesType) -> *mut HouseClass {
        if ((house as i32) < (0)) || ((house as i32) >= (HousesType_HOUSE_COUNT as i32)) {
            return std::ptr::null_mut();
        }
        return (unsafe { HouseClass::Stub_Make_House(house) });
    }
pub unsafe fn Is_Ally_5(this: *const Self, mut house: *mut HouseClass) -> bool {
        if (!(!(house).is_null())) || (!(!((*house).Class).is_null())) {
            return false;
        }
        let mut idx: i32 = (((*(*house).Class).House as i32) + (1));
        if ((idx) < (0)) || ((idx) >= (32)) {
            return false;
        }
        return (((((*this).AllyMask) >> (idx)) & (1_u32)) != (0_u32));
    }
pub unsafe fn Is_Ally_6(this: *const Self, mut house: HousesType) -> bool {
        let mut idx: i32 = ((house as i32) + (1));
        if ((idx) < (0)) || ((idx) >= (32)) {
            return false;
        }
        return (((((*this).AllyMask) >> (idx)) & (1_u32)) != (0_u32));
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerPtr_57_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerPtr_57_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerPtr_57_SyncCell<T> {}
unsafe impl<T> Send for PlayerPtr_57_SyncCell<T> {}

unsafe fn __static_init_PlayerPtr_57() -> PlayerPtr_57_SyncCell<*mut HouseClass> {
    PlayerPtr_57_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static PlayerPtr_57: std::sync::OnceLock<PlayerPtr_57_SyncCell<*mut HouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_57_get() -> &'static *mut HouseClass {
    &PlayerPtr_57.get_or_init(|| unsafe { __static_init_PlayerPtr_57() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_57_get_mut() -> &'static mut *mut HouseClass {
    let cell = PlayerPtr_57.get_or_init(|| unsafe { __static_init_PlayerPtr_57() });
    &mut (*(cell as *const PlayerPtr_57_SyncCell<*mut HouseClass> as *mut PlayerPtr_57_SyncCell<*mut HouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DummyType_198_SyncCell<T>(T);
impl<T> std::ops::Deref for DummyType_198_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DummyType_198_SyncCell<T> {}
unsafe impl<T> Send for DummyType_198_SyncCell<T> {}

unsafe fn __static_init_DummyType_198() -> DummyType_198_SyncCell<ObjectTypeClass> {
    DummyType_198_SyncCell(unsafe { 
        {
            let mut __v: ObjectTypeClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static DummyType_198: std::sync::OnceLock<DummyType_198_SyncCell<ObjectTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DummyType_198_get() -> &'static ObjectTypeClass {
    &DummyType_198.get_or_init(|| unsafe { __static_init_DummyType_198() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DummyType_198_get_mut() -> &'static mut ObjectTypeClass {
    let cell = DummyType_198.get_or_init(|| unsafe { __static_init_DummyType_198() });
    &mut (*(cell as *const DummyType_198_SyncCell<ObjectTypeClass> as *mut DummyType_198_SyncCell<ObjectTypeClass>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Infantry_58_SyncCell<T>(T);
impl<T> std::ops::Deref for Infantry_58_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Infantry_58_SyncCell<T> {}
unsafe impl<T> Send for Infantry_58_SyncCell<T> {}

unsafe fn __static_init_Infantry_58() -> Infantry_58_SyncCell<TypedPtrList_InfantryClass_> {
    Infantry_58_SyncCell(unsafe { 
        {
            let mut __v: TypedPtrList_InfantryClass_ = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Infantry_58: std::sync::OnceLock<Infantry_58_SyncCell<TypedPtrList_InfantryClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Infantry_58_get() -> &'static TypedPtrList_InfantryClass_ {
    &Infantry_58.get_or_init(|| unsafe { __static_init_Infantry_58() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Infantry_58_get_mut() -> &'static mut TypedPtrList_InfantryClass_ {
    let cell = Infantry_58.get_or_init(|| unsafe { __static_init_Infantry_58() });
    &mut (*(cell as *const Infantry_58_SyncCell<TypedPtrList_InfantryClass_> as *mut Infantry_58_SyncCell<TypedPtrList_InfantryClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Units_59_SyncCell<T>(T);
impl<T> std::ops::Deref for Units_59_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Units_59_SyncCell<T> {}
unsafe impl<T> Send for Units_59_SyncCell<T> {}

unsafe fn __static_init_Units_59() -> Units_59_SyncCell<TypedPtrList_UnitClass_> {
    Units_59_SyncCell(unsafe { 
        {
            let mut __v: TypedPtrList_UnitClass_ = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Units_59: std::sync::OnceLock<Units_59_SyncCell<TypedPtrList_UnitClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Units_59_get() -> &'static TypedPtrList_UnitClass_ {
    &Units_59.get_or_init(|| unsafe { __static_init_Units_59() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Units_59_get_mut() -> &'static mut TypedPtrList_UnitClass_ {
    let cell = Units_59.get_or_init(|| unsafe { __static_init_Units_59() });
    &mut (*(cell as *const Units_59_SyncCell<TypedPtrList_UnitClass_> as *mut Units_59_SyncCell<TypedPtrList_UnitClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Buildings_60_SyncCell<T>(T);
impl<T> std::ops::Deref for Buildings_60_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Buildings_60_SyncCell<T> {}
unsafe impl<T> Send for Buildings_60_SyncCell<T> {}

unsafe fn __static_init_Buildings_60() -> Buildings_60_SyncCell<TypedPtrList_BuildingClass_> {
    Buildings_60_SyncCell(unsafe { 
        {
            let mut __v: TypedPtrList_BuildingClass_ = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Buildings_60: std::sync::OnceLock<Buildings_60_SyncCell<TypedPtrList_BuildingClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Buildings_60_get() -> &'static TypedPtrList_BuildingClass_ {
    &Buildings_60.get_or_init(|| unsafe { __static_init_Buildings_60() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Buildings_60_get_mut() -> &'static mut TypedPtrList_BuildingClass_ {
    let cell = Buildings_60.get_or_init(|| unsafe { __static_init_Buildings_60() });
    &mut (*(cell as *const Buildings_60_SyncCell<TypedPtrList_BuildingClass_> as *mut Buildings_60_SyncCell<TypedPtrList_BuildingClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Vessels_61_SyncCell<T>(T);
impl<T> std::ops::Deref for Vessels_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Vessels_61_SyncCell<T> {}
unsafe impl<T> Send for Vessels_61_SyncCell<T> {}

unsafe fn __static_init_Vessels_61() -> Vessels_61_SyncCell<TypedPtrList_VesselClass_> {
    Vessels_61_SyncCell(unsafe { 
        {
            let mut __v: TypedPtrList_VesselClass_ = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Vessels_61: std::sync::OnceLock<Vessels_61_SyncCell<TypedPtrList_VesselClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Vessels_61_get() -> &'static TypedPtrList_VesselClass_ {
    &Vessels_61.get_or_init(|| unsafe { __static_init_Vessels_61() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Vessels_61_get_mut() -> &'static mut TypedPtrList_VesselClass_ {
    let cell = Vessels_61.get_or_init(|| unsafe { __static_init_Vessels_61() });
    &mut (*(cell as *const Vessels_61_SyncCell<TypedPtrList_VesselClass_> as *mut Vessels_61_SyncCell<TypedPtrList_VesselClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Aircraft_62_SyncCell<T>(T);
impl<T> std::ops::Deref for Aircraft_62_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Aircraft_62_SyncCell<T> {}
unsafe impl<T> Send for Aircraft_62_SyncCell<T> {}

unsafe fn __static_init_Aircraft_62() -> Aircraft_62_SyncCell<TypedPtrList_AircraftClass_> {
    Aircraft_62_SyncCell(unsafe { 
        {
            let mut __v: TypedPtrList_AircraftClass_ = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Aircraft_62: std::sync::OnceLock<Aircraft_62_SyncCell<TypedPtrList_AircraftClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Aircraft_62_get() -> &'static TypedPtrList_AircraftClass_ {
    &Aircraft_62.get_or_init(|| unsafe { __static_init_Aircraft_62() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Aircraft_62_get_mut() -> &'static mut TypedPtrList_AircraftClass_ {
    let cell = Aircraft_62.get_or_init(|| unsafe { __static_init_Aircraft_62() });
    &mut (*(cell as *const Aircraft_62_SyncCell<TypedPtrList_AircraftClass_> as *mut Aircraft_62_SyncCell<TypedPtrList_AircraftClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Logic_63_SyncCell<T>(T);
impl<T> std::ops::Deref for Logic_63_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Logic_63_SyncCell<T> {}
unsafe impl<T> Send for Logic_63_SyncCell<T> {}

unsafe fn __static_init_Logic_63() -> Logic_63_SyncCell<LogicClass> {
    Logic_63_SyncCell(unsafe {  <LogicClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static Logic_63: std::sync::OnceLock<Logic_63_SyncCell<LogicClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Logic_63_get() -> &'static LogicClass {
    &Logic_63.get_or_init(|| unsafe { __static_init_Logic_63() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Logic_63_get_mut() -> &'static mut LogicClass {
    let cell = Logic_63.get_or_init(|| unsafe { __static_init_Logic_63() });
    &mut (*(cell as *const Logic_63_SyncCell<LogicClass> as *mut Logic_63_SyncCell<LogicClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CurrentObject_64_SyncCell<T>(T);
impl<T> std::ops::Deref for CurrentObject_64_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CurrentObject_64_SyncCell<T> {}
unsafe impl<T> Send for CurrentObject_64_SyncCell<T> {}

unsafe fn __static_init_CurrentObject_64() -> CurrentObject_64_SyncCell<DynamicVectorArrayClass_ObjectClass_ptr__10__0_,> {
    CurrentObject_64_SyncCell(unsafe { 
    {
        let mut __v: DynamicVectorArrayClass_ObjectClass_ptr__10__0_ =
            std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static CurrentObject_64: std::sync::OnceLock<CurrentObject_64_SyncCell<DynamicVectorArrayClass_ObjectClass_ptr__10__0_,>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CurrentObject_64_get() -> &'static DynamicVectorArrayClass_ObjectClass_ptr__10__0_ {
    &CurrentObject_64.get_or_init(|| unsafe { __static_init_CurrentObject_64() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CurrentObject_64_get_mut() -> &'static mut DynamicVectorArrayClass_ObjectClass_ptr__10__0_ {
    let cell = CurrentObject_64.get_or_init(|| unsafe { __static_init_CurrentObject_64() });
    &mut (*(cell as *const CurrentObject_64_SyncCell<DynamicVectorArrayClass_ObjectClass_ptr__10__0_,> as *mut CurrentObject_64_SyncCell<DynamicVectorArrayClass_ObjectClass_ptr__10__0_,>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AllowVoice_65_SyncCell<T>(T);
impl<T> std::ops::Deref for AllowVoice_65_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AllowVoice_65_SyncCell<T> {}
unsafe impl<T> Send for AllowVoice_65_SyncCell<T> {}

unsafe fn __static_init_AllowVoice_65() -> AllowVoice_65_SyncCell<bool> {
    AllowVoice_65_SyncCell(unsafe {  true 
    })
}

/// The static, initialised exactly once.
pub static AllowVoice_65: std::sync::OnceLock<AllowVoice_65_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AllowVoice_65_get() -> &'static bool {
    &AllowVoice_65.get_or_init(|| unsafe { __static_init_AllowVoice_65() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AllowVoice_65_get_mut() -> &'static mut bool {
    let cell = AllowVoice_65.get_or_init(|| unsafe { __static_init_AllowVoice_65() });
    &mut (*(cell as *const AllowVoice_65_SyncCell<bool> as *mut AllowVoice_65_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FormMove_66_SyncCell<T>(T);
impl<T> std::ops::Deref for FormMove_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FormMove_66_SyncCell<T> {}
unsafe impl<T> Send for FormMove_66_SyncCell<T> {}

unsafe fn __static_init_FormMove_66() -> FormMove_66_SyncCell<bool> {
    FormMove_66_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static FormMove_66: std::sync::OnceLock<FormMove_66_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FormMove_66_get() -> &'static bool {
    &FormMove_66.get_or_init(|| unsafe { __static_init_FormMove_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FormMove_66_get_mut() -> &'static mut bool {
    let cell = FormMove_66.get_or_init(|| unsafe { __static_init_FormMove_66() });
    &mut (*(cell as *const FormMove_66_SyncCell<bool> as *mut FormMove_66_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FormSpeed_67_SyncCell<T>(T);
impl<T> std::ops::Deref for FormSpeed_67_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FormSpeed_67_SyncCell<T> {}
unsafe impl<T> Send for FormSpeed_67_SyncCell<T> {}

unsafe fn __static_init_FormSpeed_67() -> FormSpeed_67_SyncCell<SpeedType> {
    FormSpeed_67_SyncCell(unsafe {  SpeedType_SPEED_WHEEL 
    })
}

/// The static, initialised exactly once.
pub static FormSpeed_67: std::sync::OnceLock<FormSpeed_67_SyncCell<SpeedType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FormSpeed_67_get() -> &'static SpeedType {
    &FormSpeed_67.get_or_init(|| unsafe { __static_init_FormSpeed_67() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FormSpeed_67_get_mut() -> &'static mut SpeedType {
    let cell = FormSpeed_67.get_or_init(|| unsafe { __static_init_FormSpeed_67() });
    &mut (*(cell as *const FormSpeed_67_SyncCell<SpeedType> as *mut FormSpeed_67_SyncCell<SpeedType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FormMaxSpeed_68_SyncCell<T>(T);
impl<T> std::ops::Deref for FormMaxSpeed_68_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FormMaxSpeed_68_SyncCell<T> {}
unsafe impl<T> Send for FormMaxSpeed_68_SyncCell<T> {}

unsafe fn __static_init_FormMaxSpeed_68() -> FormMaxSpeed_68_SyncCell<MPHType> {
    FormMaxSpeed_68_SyncCell(unsafe {  MPHType_MPH_LIGHT_SPEED 
    })
}

/// The static, initialised exactly once.
pub static FormMaxSpeed_68: std::sync::OnceLock<FormMaxSpeed_68_SyncCell<MPHType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FormMaxSpeed_68_get() -> &'static MPHType {
    &FormMaxSpeed_68.get_or_init(|| unsafe { __static_init_FormMaxSpeed_68() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FormMaxSpeed_68_get_mut() -> &'static mut MPHType {
    let cell = FormMaxSpeed_68.get_or_init(|| unsafe { __static_init_FormMaxSpeed_68() });
    &mut (*(cell as *const FormMaxSpeed_68_SyncCell<MPHType> as *mut FormMaxSpeed_68_SyncCell<MPHType>)).0
}
pub unsafe fn Unselect_All_199() -> bool {
    (*Stub_UnselectAllCount_152_get_mut()).postfix_inc();
    'loop_: while ((unsafe {
        DynamicVectorArrayClass_ObjectClass_ptr__10__0_::Count_3(
            &raw const (*CurrentObject_64_get_mut()),
        )
    }) > (0))
    {
        let mut obj: *mut ObjectClass = (*(unsafe {
            DynamicVectorArrayClass_ObjectClass_ptr__10__0_::operator_index_5(
                &raw mut (*CurrentObject_64_get_mut()),
                0_u32,
            )
        }));
        let mut before: i32 = (unsafe {
            DynamicVectorArrayClass_ObjectClass_ptr__10__0_::Count_3(
                &raw const (*CurrentObject_64_get_mut()),
            )
        });
        (unsafe { ObjectClass::Unselect(&raw mut (*(obj as *mut ObjectClass))) });
        if ((unsafe {
            DynamicVectorArrayClass_ObjectClass_ptr__10__0_::Count_3(
                &raw const (*CurrentObject_64_get_mut()),
            )
        }) >= (before))
        {
            break;
        }
    }
    return true;
}
pub unsafe fn Unselect_All_Except_200(mut except: *mut ObjectClass) -> bool {
    (*Stub_UnselectAllCount_152_get_mut()).postfix_inc();
    {
        let mut i: i32 = ((unsafe {
            DynamicVectorArrayClass_ObjectClass_ptr__10__0_::Count_3(
                &raw const (*CurrentObject_64_get_mut()),
            )
        }) - (1));
        'loop_: while ((i) >= (0)) {
            'for_body: {
                let mut obj: *mut ObjectClass = (*(unsafe {
                    DynamicVectorArrayClass_ObjectClass_ptr__10__0_::operator_index_5(
                        &raw mut (*CurrentObject_64_get_mut()),
                        (i as u32),
                    )
                }));
                if ((obj) != (except)) {
                    (unsafe { ObjectClass::Unselect(&raw mut (*(obj as *mut ObjectClass))) });
                }
            }
            i.postfix_dec();
        }
    }
    return true;
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TriggerPool_201_SyncCell<T>(T);
impl<T> std::ops::Deref for TriggerPool_201_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TriggerPool_201_SyncCell<T> {}
unsafe impl<T> Send for TriggerPool_201_SyncCell<T> {}

unsafe fn __static_init_TriggerPool_201() -> TriggerPool_201_SyncCell<[TriggerClass; 64]> {
    TriggerPool_201_SyncCell(unsafe { 
        std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: TriggerClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static TriggerPool_201: std::sync::OnceLock<TriggerPool_201_SyncCell<[TriggerClass; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TriggerPool_201_get() -> &'static [TriggerClass; 64] {
    &TriggerPool_201.get_or_init(|| unsafe { __static_init_TriggerPool_201() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TriggerPool_201_get_mut() -> &'static mut [TriggerClass; 64] {
    let cell = TriggerPool_201.get_or_init(|| unsafe { __static_init_TriggerPool_201() });
    &mut (*(cell as *const TriggerPool_201_SyncCell<[TriggerClass; 64]> as *mut TriggerPool_201_SyncCell<[TriggerClass; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TriggerPoolCount_202_SyncCell<T>(T);
impl<T> std::ops::Deref for TriggerPoolCount_202_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TriggerPoolCount_202_SyncCell<T> {}
unsafe impl<T> Send for TriggerPoolCount_202_SyncCell<T> {}

unsafe fn __static_init_TriggerPoolCount_202() -> TriggerPoolCount_202_SyncCell<i32> {
    TriggerPoolCount_202_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static TriggerPoolCount_202: std::sync::OnceLock<TriggerPoolCount_202_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TriggerPoolCount_202_get() -> &'static i32 {
    &TriggerPoolCount_202.get_or_init(|| unsafe { __static_init_TriggerPoolCount_202() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TriggerPoolCount_202_get_mut() -> &'static mut i32 {
    let cell = TriggerPoolCount_202.get_or_init(|| unsafe { __static_init_TriggerPoolCount_202() });
    &mut (*(cell as *const TriggerPoolCount_202_SyncCell<i32> as *mut TriggerPoolCount_202_SyncCell<i32>)).0
}
pub unsafe fn Find_Or_Make_203(mut type_: *mut TriggerTypeClass) -> *mut TriggerClass {
    (*Stub_FindOrMakeCount_151_get_mut()).postfix_inc();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*TriggerPoolCount_202_get_mut()))
        {
            'for_body: {
                if (((*TriggerPool_201_get_mut())
                    [(i) as usize]
                    .Class)
                    == (type_))
                {
                    return (&mut (*TriggerPool_201_get_mut())
                        [(i) as usize] as *mut TriggerClass);
                }
            }
            i.postfix_inc();
        }
    }
    if ((*TriggerPoolCount_202_get_mut()) >= (64)) {
        return std::ptr::null_mut();
    }
    let mut t: *mut TriggerClass =
        (&mut (*TriggerPool_201_get_mut())
            [(*TriggerPoolCount_202_get_mut()) as usize]
            as *mut TriggerClass);
    (*t).Id = (*TriggerPoolCount_202_get_mut());
    (*t).Class = type_;
    (*t).AttachCount = 0;
    (*t).Cell = (-1_i32 as i16);
    (*TriggerPoolCount_202_get_mut()).postfix_inc();
    return t;
}
pub unsafe fn House_Bit_204(mut house: *mut HouseClass) -> i32 {
    let mut idx: i32 = if (!(house).is_null()) && (!((*house).Class).is_null()) {
        (((*(*house).Class).House as i32) + (1))
    } else {
        0
    };
    if ((idx) < (0)) {
        idx = 0;
    }
    if ((idx) >= (32)) {
        idx = 31;
    }
    return idx;
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuff_69_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuff_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuff_69_SyncCell<T> {}
unsafe impl<T> Send for SeenBuff_69_SyncCell<T> {}

unsafe fn __static_init_SeenBuff_69() -> SeenBuff_69_SyncCell<GraphicBufferClass> {
    SeenBuff_69_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static SeenBuff_69: std::sync::OnceLock<SeenBuff_69_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_69_get() -> &'static GraphicBufferClass {
    &SeenBuff_69.get_or_init(|| unsafe { __static_init_SeenBuff_69() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_69_get_mut() -> &'static mut GraphicBufferClass {
    let cell = SeenBuff_69.get_or_init(|| unsafe { __static_init_SeenBuff_69() });
    &mut (*(cell as *const SeenBuff_69_SyncCell<GraphicBufferClass> as *mut SeenBuff_69_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HidPage_70_SyncCell<T>(T);
impl<T> std::ops::Deref for HidPage_70_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HidPage_70_SyncCell<T> {}
unsafe impl<T> Send for HidPage_70_SyncCell<T> {}

unsafe fn __static_init_HidPage_70() -> HidPage_70_SyncCell<GraphicBufferClass> {
    HidPage_70_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HidPage_70: std::sync::OnceLock<HidPage_70_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HidPage_70_get() -> &'static GraphicBufferClass {
    &HidPage_70.get_or_init(|| unsafe { __static_init_HidPage_70() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HidPage_70_get_mut() -> &'static mut GraphicBufferClass {
    let cell = HidPage_70.get_or_init(|| unsafe { __static_init_HidPage_70() });
    &mut (*(cell as *const HidPage_70_SyncCell<GraphicBufferClass> as *mut HidPage_70_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenPage_71_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenPage_71_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenPage_71_SyncCell<T> {}
unsafe impl<T> Send for SeenPage_71_SyncCell<T> {}

unsafe fn __static_init_SeenPage_71() -> SeenPage_71_SyncCell<GraphicBufferClass> {
    SeenPage_71_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static SeenPage_71: std::sync::OnceLock<SeenPage_71_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenPage_71_get() -> &'static GraphicBufferClass {
    &SeenPage_71.get_or_init(|| unsafe { __static_init_SeenPage_71() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenPage_71_get_mut() -> &'static mut GraphicBufferClass {
    let cell = SeenPage_71.get_or_init(|| unsafe { __static_init_SeenPage_71() });
    &mut (*(cell as *const SeenPage_71_SyncCell<GraphicBufferClass> as *mut SeenPage_71_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPageStorage_205_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPageStorage_205_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPageStorage_205_SyncCell<T> {}
unsafe impl<T> Send for LogicPageStorage_205_SyncCell<T> {}

unsafe fn __static_init_LogicPageStorage_205() -> LogicPageStorage_205_SyncCell<GraphicBufferClass> {
    LogicPageStorage_205_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static LogicPageStorage_205: std::sync::OnceLock<LogicPageStorage_205_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPageStorage_205_get() -> &'static GraphicBufferClass {
    &LogicPageStorage_205.get_or_init(|| unsafe { __static_init_LogicPageStorage_205() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPageStorage_205_get_mut() -> &'static mut GraphicBufferClass {
    let cell = LogicPageStorage_205.get_or_init(|| unsafe { __static_init_LogicPageStorage_205() });
    &mut (*(cell as *const LogicPageStorage_205_SyncCell<GraphicBufferClass> as *mut LogicPageStorage_205_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPage_72_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPage_72_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPage_72_SyncCell<T> {}
unsafe impl<T> Send for LogicPage_72_SyncCell<T> {}

unsafe fn __static_init_LogicPage_72() -> LogicPage_72_SyncCell<*mut GraphicBufferClass> {
    LogicPage_72_SyncCell(unsafe { 
        (&raw mut (*LogicPageStorage_205_get_mut())
            as *mut GraphicBufferClass)
    
    })
}

/// The static, initialised exactly once.
pub static LogicPage_72: std::sync::OnceLock<LogicPage_72_SyncCell<*mut GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_72_get() -> &'static *mut GraphicBufferClass {
    &LogicPage_72.get_or_init(|| unsafe { __static_init_LogicPage_72() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_72_get_mut() -> &'static mut *mut GraphicBufferClass {
    let cell = LogicPage_72.get_or_init(|| unsafe { __static_init_LogicPage_72() });
    &mut (*(cell as *const LogicPage_72_SyncCell<*mut GraphicBufferClass> as *mut LogicPage_72_SyncCell<*mut GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GamePalette_73_SyncCell<T>(T);
impl<T> std::ops::Deref for GamePalette_73_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GamePalette_73_SyncCell<T> {}
unsafe impl<T> Send for GamePalette_73_SyncCell<T> {}

unsafe fn __static_init_GamePalette_73() -> GamePalette_73_SyncCell<PaletteClass> {
    GamePalette_73_SyncCell(unsafe { 
        {
            let mut __v: PaletteClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static GamePalette_73: std::sync::OnceLock<GamePalette_73_SyncCell<PaletteClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_73_get() -> &'static PaletteClass {
    &GamePalette_73.get_or_init(|| unsafe { __static_init_GamePalette_73() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_73_get_mut() -> &'static mut PaletteClass {
    let cell = GamePalette_73.get_or_init(|| unsafe { __static_init_GamePalette_73() });
    &mut (*(cell as *const GamePalette_73_SyncCell<PaletteClass> as *mut GamePalette_73_SyncCell<PaletteClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OriginalPalette_74_SyncCell<T>(T);
impl<T> std::ops::Deref for OriginalPalette_74_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OriginalPalette_74_SyncCell<T> {}
unsafe impl<T> Send for OriginalPalette_74_SyncCell<T> {}

unsafe fn __static_init_OriginalPalette_74() -> OriginalPalette_74_SyncCell<PaletteClass> {
    OriginalPalette_74_SyncCell(unsafe { 
        {
            let mut __v: PaletteClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static OriginalPalette_74: std::sync::OnceLock<OriginalPalette_74_SyncCell<PaletteClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OriginalPalette_74_get() -> &'static PaletteClass {
    &OriginalPalette_74.get_or_init(|| unsafe { __static_init_OriginalPalette_74() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OriginalPalette_74_get_mut() -> &'static mut PaletteClass {
    let cell = OriginalPalette_74.get_or_init(|| unsafe { __static_init_OriginalPalette_74() });
    &mut (*(cell as *const OriginalPalette_74_SyncCell<PaletteClass> as *mut OriginalPalette_74_SyncCell<PaletteClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ColorRemaps_75_SyncCell<T>(T);
impl<T> std::ops::Deref for ColorRemaps_75_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ColorRemaps_75_SyncCell<T> {}
unsafe impl<T> Send for ColorRemaps_75_SyncCell<T> {}

unsafe fn __static_init_ColorRemaps_75() -> ColorRemaps_75_SyncCell<[RemapControlType; 11]> {
    ColorRemaps_75_SyncCell(unsafe { 
        std::array::from_fn::<_, 11, _>(|_| {
            let mut __v: RemapControlType = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static ColorRemaps_75: std::sync::OnceLock<ColorRemaps_75_SyncCell<[RemapControlType; 11]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ColorRemaps_75_get() -> &'static [RemapControlType; 11] {
    &ColorRemaps_75.get_or_init(|| unsafe { __static_init_ColorRemaps_75() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ColorRemaps_75_get_mut() -> &'static mut [RemapControlType; 11] {
    let cell = ColorRemaps_75.get_or_init(|| unsafe { __static_init_ColorRemaps_75() });
    &mut (*(cell as *const ColorRemaps_75_SyncCell<[RemapControlType; 11]> as *mut ColorRemaps_75_SyncCell<[RemapControlType; 11]>)).0
}
pub unsafe fn Palette_Fade_206(mut value: u8, mut color: i32, mut amount: i32) -> i32 {
    let mut v: i32 = ((((value as i32) * ((255) - (amount))) + ((color) * (amount))) / (255));
    if ((v) < (0)) {
        v = 0;
    }
    if ((v) > (255)) {
        v = 255;
    }
    return v;
}
pub unsafe fn Build_Fading_Table_207(
    mut palette: *const u8,
    mut table: *mut u8,
    mut color: i32,
    mut amount: i32,
) {
    (*Stub_PaletteBuildCount_147_get_mut()).postfix_inc();
    if (!(!(palette).is_null())) || (!(!(table).is_null())) {
        return;
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (256)) {
            'for_body: {
                (*table.offset((i) as isize)) =
                    ((unsafe { Palette_Fade_206((*palette.offset((i) as isize)), color, amount) })
                        as u8);
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn Conquer_Build_Fading_Table_208(
    palette: *const PaletteClass,
    mut table: *mut u8,
    mut color: i32,
    mut amount: i32,
) {
    (unsafe { Build_Fading_Table_207((*palette).Data.as_ptr(), table, color, amount) });
}
pub unsafe fn Make_Fading_Table_209(
    palette: *const PaletteClass,
    mut table: *mut u8,
    mut color: i32,
    mut amount: i32,
) {
    (unsafe { Build_Fading_Table_207((*palette).Data.as_ptr(), table, color, amount) });
}
pub unsafe fn Build_Translucent_Impl_210(
    palette: *const PaletteClass,
    mut cols: *const TLucentType,
    mut count: i32,
    mut table: *mut u8,
) {
    (*Stub_PaletteBuildCount_147_get_mut()).postfix_inc();
    if (!(!(cols).is_null())) || (!(!(table).is_null())) {
        return;
    }
    {
        let mut e: i32 = 0;
        'loop_: while ((e) < (count)) {
            'for_body: {
                {
                    let mut i: i32 = 0;
                    'loop__28: while ((i) < (256)) {
                        'for_body_18: {
                            let mut v: i32 = ((((((*palette).Data[(i) as usize] as i32)
                                + (((*cols.offset((e) as isize)).Source) * (2)))
                                + ((*cols.offset((e) as isize)).Dest))
                                + ((*cols.offset((e) as isize)).Translucency))
                                + ((*cols.offset((e) as isize)).Padding));
                            (*table.offset((((e) * (256)) + (i)) as isize)) = (((v) & (255)) as u8);
                        }
                        i.postfix_inc();
                    }
                }
            }
            e.postfix_inc();
        }
    }
}
pub unsafe fn Build_Translucent_Table_211(
    palette: *const PaletteClass,
    mut cols: *const TLucentType,
    mut count: i32,
    mut table: *mut u8,
) {
    (unsafe { Build_Translucent_Impl_210(palette, cols, count, table) });
}
pub unsafe fn Conquer_Build_Translucent_Table_212(
    palette: *const PaletteClass,
    mut cols: *const TLucentType,
    mut count: i32,
    mut table: *mut u8,
) {
    (unsafe { Build_Translucent_Impl_210(palette, cols, count, table) });
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Theaters_76_SyncCell<T>(T);
impl<T> std::ops::Deref for Theaters_76_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Theaters_76_SyncCell<T> {}
unsafe impl<T> Send for Theaters_76_SyncCell<T> {}

unsafe fn __static_init_Theaters_76() -> Theaters_76_SyncCell<[TheaterDataType; 4]> {
    Theaters_76_SyncCell(unsafe { 
        [
            TheaterDataType {
                Name: std::mem::transmute(*b"TEMPERATE\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"TEMPERATE\0"),
                Suffix: [0 as c_char; 4],
            },
            TheaterDataType {
                Name: std::mem::transmute(*b"SNOW\0\0\0\0\0\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"SNOW\0\0\0\0\0\0"),
                Suffix: [0 as c_char; 4],
            },
            TheaterDataType {
                Name: std::mem::transmute(*b"INTERIOR\0\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"INTERIOR\0\0"),
                Suffix: [0 as c_char; 4],
            },
            <TheaterDataType>::default(),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static Theaters_76: std::sync::OnceLock<Theaters_76_SyncCell<[TheaterDataType; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Theaters_76_get() -> &'static [TheaterDataType; 4] {
    &Theaters_76.get_or_init(|| unsafe { __static_init_Theaters_76() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Theaters_76_get_mut() -> &'static mut [TheaterDataType; 4] {
    let cell = Theaters_76.get_or_init(|| unsafe { __static_init_Theaters_76() });
    &mut (*(cell as *const Theaters_76_SyncCell<[TheaterDataType; 4]> as *mut Theaters_76_SyncCell<[TheaterDataType; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TheaterBufferObj_213_SyncCell<T>(T);
impl<T> std::ops::Deref for TheaterBufferObj_213_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TheaterBufferObj_213_SyncCell<T> {}
unsafe impl<T> Send for TheaterBufferObj_213_SyncCell<T> {}

unsafe fn __static_init_TheaterBufferObj_213() -> TheaterBufferObj_213_SyncCell<Buffer> {
    TheaterBufferObj_213_SyncCell(unsafe { 
        {
            let mut __v: Buffer = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static TheaterBufferObj_213: std::sync::OnceLock<TheaterBufferObj_213_SyncCell<Buffer>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TheaterBufferObj_213_get() -> &'static Buffer {
    &TheaterBufferObj_213.get_or_init(|| unsafe { __static_init_TheaterBufferObj_213() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TheaterBufferObj_213_get_mut() -> &'static mut Buffer {
    let cell = TheaterBufferObj_213.get_or_init(|| unsafe { __static_init_TheaterBufferObj_213() });
    &mut (*(cell as *const TheaterBufferObj_213_SyncCell<Buffer> as *mut TheaterBufferObj_213_SyncCell<Buffer>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TheaterBuffer_77_SyncCell<T>(T);
impl<T> std::ops::Deref for TheaterBuffer_77_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TheaterBuffer_77_SyncCell<T> {}
unsafe impl<T> Send for TheaterBuffer_77_SyncCell<T> {}

unsafe fn __static_init_TheaterBuffer_77() -> TheaterBuffer_77_SyncCell<*mut Buffer> {
    TheaterBuffer_77_SyncCell(unsafe { 
        (&raw mut (*TheaterBufferObj_213_get_mut())
            as *mut Buffer)
    
    })
}

/// The static, initialised exactly once.
pub static TheaterBuffer_77: std::sync::OnceLock<TheaterBuffer_77_SyncCell<*mut Buffer>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TheaterBuffer_77_get() -> &'static *mut Buffer {
    &TheaterBuffer_77.get_or_init(|| unsafe { __static_init_TheaterBuffer_77() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TheaterBuffer_77_get_mut() -> &'static mut *mut Buffer {
    let cell = TheaterBuffer_77.get_or_init(|| unsafe { __static_init_TheaterBuffer_77() });
    &mut (*(cell as *const TheaterBuffer_77_SyncCell<*mut Buffer> as *mut TheaterBuffer_77_SyncCell<*mut Buffer>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FastKey_78_SyncCell<T>(T);
impl<T> std::ops::Deref for FastKey_78_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FastKey_78_SyncCell<T> {}
unsafe impl<T> Send for FastKey_78_SyncCell<T> {}

unsafe fn __static_init_FastKey_78() -> FastKey_78_SyncCell<*mut c_void> {
    FastKey_78_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static FastKey_78: std::sync::OnceLock<FastKey_78_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FastKey_78_get() -> &'static *mut c_void {
    &FastKey_78.get_or_init(|| unsafe { __static_init_FastKey_78() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FastKey_78_get_mut() -> &'static mut *mut c_void {
    let cell = FastKey_78.get_or_init(|| unsafe { __static_init_FastKey_78() });
    &mut (*(cell as *const FastKey_78_SyncCell<*mut c_void> as *mut FastKey_78_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastTheater_79_SyncCell<T>(T);
impl<T> std::ops::Deref for LastTheater_79_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastTheater_79_SyncCell<T> {}
unsafe impl<T> Send for LastTheater_79_SyncCell<T> {}

unsafe fn __static_init_LastTheater_79() -> LastTheater_79_SyncCell<TheaterType> {
    LastTheater_79_SyncCell(unsafe {  TheaterType_THEATER_NONE 
    })
}

/// The static, initialised exactly once.
pub static LastTheater_79: std::sync::OnceLock<LastTheater_79_SyncCell<TheaterType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastTheater_79_get() -> &'static TheaterType {
    &LastTheater_79.get_or_init(|| unsafe { __static_init_LastTheater_79() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastTheater_79_get_mut() -> &'static mut TheaterType {
    let cell = LastTheater_79.get_or_init(|| unsafe { __static_init_LastTheater_79() });
    &mut (*(cell as *const LastTheater_79_SyncCell<TheaterType> as *mut LastTheater_79_SyncCell<TheaterType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TheaterData_81_SyncCell<T>(T);
impl<T> std::ops::Deref for TheaterData_81_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TheaterData_81_SyncCell<T> {}
unsafe impl<T> Send for TheaterData_81_SyncCell<T> {}

unsafe fn __static_init_TheaterData_81() -> TheaterData_81_SyncCell<*mut MFCD> {
    TheaterData_81_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static TheaterData_81: std::sync::OnceLock<TheaterData_81_SyncCell<*mut MFCD>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TheaterData_81_get() -> &'static *mut MFCD {
    &TheaterData_81.get_or_init(|| unsafe { __static_init_TheaterData_81() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TheaterData_81_get_mut() -> &'static mut *mut MFCD {
    let cell = TheaterData_81.get_or_init(|| unsafe { __static_init_TheaterData_81() });
    &mut (*(cell as *const TheaterData_81_SyncCell<*mut MFCD> as *mut TheaterData_81_SyncCell<*mut MFCD>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DummyIconset_214_SyncCell<T>(T);
impl<T> std::ops::Deref for DummyIconset_214_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DummyIconset_214_SyncCell<T> {}
unsafe impl<T> Send for DummyIconset_214_SyncCell<T> {}

unsafe fn __static_init_DummyIconset_214() -> DummyIconset_214_SyncCell<[u8; 256]> {
    DummyIconset_214_SyncCell(unsafe {  [0_u8; 256] 
    })
}

/// The static, initialised exactly once.
pub static DummyIconset_214: std::sync::OnceLock<DummyIconset_214_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DummyIconset_214_get() -> &'static [u8; 256] {
    &DummyIconset_214.get_or_init(|| unsafe { __static_init_DummyIconset_214() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DummyIconset_214_get_mut() -> &'static mut [u8; 256] {
    let cell = DummyIconset_214.get_or_init(|| unsafe { __static_init_DummyIconset_214() });
    &mut (*(cell as *const DummyIconset_214_SyncCell<[u8; 256]> as *mut DummyIconset_214_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DummyIconsetInit_215_SyncCell<T>(T);
impl<T> std::ops::Deref for DummyIconsetInit_215_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DummyIconsetInit_215_SyncCell<T> {}
unsafe impl<T> Send for DummyIconsetInit_215_SyncCell<T> {}

unsafe fn __static_init_DummyIconsetInit_215() -> DummyIconsetInit_215_SyncCell<bool> {
    DummyIconsetInit_215_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static DummyIconsetInit_215: std::sync::OnceLock<DummyIconsetInit_215_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DummyIconsetInit_215_get() -> &'static bool {
    &DummyIconsetInit_215.get_or_init(|| unsafe { __static_init_DummyIconsetInit_215() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DummyIconsetInit_215_get_mut() -> &'static mut bool {
    let cell = DummyIconsetInit_215.get_or_init(|| unsafe { __static_init_DummyIconsetInit_215() });
    &mut (*(cell as *const DummyIconsetInit_215_SyncCell<bool> as *mut DummyIconsetInit_215_SyncCell<bool>)).0
}
pub unsafe fn Dummy_Iconset_Ptr_216() -> *mut u8 {
    if !(*DummyIconsetInit_215_get_mut()) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (256)) {
                'for_body: {
                    (*DummyIconset_214_get_mut())
                        [(i) as usize] = (i as u8);
                }
                i.postfix_inc();
            }
        }
        (*DummyIconsetInit_215_get_mut()) = true;
    }
    return (*DummyIconset_214_get_mut()).as_mut_ptr();
}

pub unsafe fn Load_Alloc_Data_217(file: *mut RawFileClass) -> *const c_void {
    (*Stub_LoadAllocCount_150_get_mut()).postfix_inc();
    return ((unsafe { Dummy_Iconset_Ptr_216() }) as *const c_void);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INISection_218_SyncCell<T>(T);
impl<T> std::ops::Deref for INISection_218_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for INISection_218_SyncCell<T> {}
unsafe impl<T> Send for INISection_218_SyncCell<T> {}

unsafe fn __static_init_INISection_218() -> INISection_218_SyncCell<[[c_char; 32]; 256]> {
    INISection_218_SyncCell(unsafe {  [[(0 as c_char); 32]; 256] 
    })
}

/// The static, initialised exactly once.
pub static INISection_218: std::sync::OnceLock<INISection_218_SyncCell<[[c_char; 32]; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INISection_218_get() -> &'static [[c_char; 32]; 256] {
    &INISection_218.get_or_init(|| unsafe { __static_init_INISection_218() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INISection_218_get_mut() -> &'static mut [[c_char; 32]; 256] {
    let cell = INISection_218.get_or_init(|| unsafe { __static_init_INISection_218() });
    &mut (*(cell as *const INISection_218_SyncCell<[[c_char; 32]; 256]> as *mut INISection_218_SyncCell<[[c_char; 32]; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INIEntry_219_SyncCell<T>(T);
impl<T> std::ops::Deref for INIEntry_219_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for INIEntry_219_SyncCell<T> {}
unsafe impl<T> Send for INIEntry_219_SyncCell<T> {}

unsafe fn __static_init_INIEntry_219() -> INIEntry_219_SyncCell<[[c_char; 64]; 256]> {
    INIEntry_219_SyncCell(unsafe {  [[(0 as c_char); 64]; 256] 
    })
}

/// The static, initialised exactly once.
pub static INIEntry_219: std::sync::OnceLock<INIEntry_219_SyncCell<[[c_char; 64]; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INIEntry_219_get() -> &'static [[c_char; 64]; 256] {
    &INIEntry_219.get_or_init(|| unsafe { __static_init_INIEntry_219() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INIEntry_219_get_mut() -> &'static mut [[c_char; 64]; 256] {
    let cell = INIEntry_219.get_or_init(|| unsafe { __static_init_INIEntry_219() });
    &mut (*(cell as *const INIEntry_219_SyncCell<[[c_char; 64]; 256]> as *mut INIEntry_219_SyncCell<[[c_char; 64]; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INIValue_220_SyncCell<T>(T);
impl<T> std::ops::Deref for INIValue_220_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for INIValue_220_SyncCell<T> {}
unsafe impl<T> Send for INIValue_220_SyncCell<T> {}

unsafe fn __static_init_INIValue_220() -> INIValue_220_SyncCell<[i32; 256]> {
    INIValue_220_SyncCell(unsafe {  [0_i32; 256] 
    })
}

/// The static, initialised exactly once.
pub static INIValue_220: std::sync::OnceLock<INIValue_220_SyncCell<[i32; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INIValue_220_get() -> &'static [i32; 256] {
    &INIValue_220.get_or_init(|| unsafe { __static_init_INIValue_220() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INIValue_220_get_mut() -> &'static mut [i32; 256] {
    let cell = INIValue_220.get_or_init(|| unsafe { __static_init_INIValue_220() });
    &mut (*(cell as *const INIValue_220_SyncCell<[i32; 256]> as *mut INIValue_220_SyncCell<[i32; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INITrig_221_SyncCell<T>(T);
impl<T> std::ops::Deref for INITrig_221_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for INITrig_221_SyncCell<T> {}
unsafe impl<T> Send for INITrig_221_SyncCell<T> {}

unsafe fn __static_init_INITrig_221() -> INITrig_221_SyncCell<[*mut TriggerTypeClass; 256]> {
    INITrig_221_SyncCell(unsafe {  [std::ptr::null_mut(); 256] 
    })
}

/// The static, initialised exactly once.
pub static INITrig_221: std::sync::OnceLock<INITrig_221_SyncCell<[*mut TriggerTypeClass; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INITrig_221_get() -> &'static [*mut TriggerTypeClass; 256] {
    &INITrig_221.get_or_init(|| unsafe { __static_init_INITrig_221() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INITrig_221_get_mut() -> &'static mut [*mut TriggerTypeClass; 256] {
    let cell = INITrig_221.get_or_init(|| unsafe { __static_init_INITrig_221() });
    &mut (*(cell as *const INITrig_221_SyncCell<[*mut TriggerTypeClass; 256]> as *mut INITrig_221_SyncCell<[*mut TriggerTypeClass; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INICount_222_SyncCell<T>(T);
impl<T> std::ops::Deref for INICount_222_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for INICount_222_SyncCell<T> {}
unsafe impl<T> Send for INICount_222_SyncCell<T> {}

unsafe fn __static_init_INICount_222() -> INICount_222_SyncCell<i32> {
    INICount_222_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static INICount_222: std::sync::OnceLock<INICount_222_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INICount_222_get() -> &'static i32 {
    &INICount_222.get_or_init(|| unsafe { __static_init_INICount_222() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INICount_222_get_mut() -> &'static mut i32 {
    let cell = INICount_222.get_or_init(|| unsafe { __static_init_INICount_222() });
    &mut (*(cell as *const INICount_222_SyncCell<i32> as *mut INICount_222_SyncCell<i32>)).0
}
pub unsafe fn INI_Find_223(
    mut section: *const c_char,
    mut entry: *const c_char,
) -> i32 {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*INICount_222_get_mut())) {
            'for_body: {
                if ((cnc_strcmp(
                    ((*INISection_218_get_mut())
                        [(i) as usize]
                        .as_mut_ptr())
                    .cast_const(),
                    section,
                )) == (0))
                    && ((cnc_strcmp(
                        ((*INIEntry_219_get_mut())
                            [(i) as usize]
                            .as_mut_ptr())
                        .cast_const(),
                        entry,
                    )) == (0))
                {
                    return i;
                }
            }
            i.postfix_inc();
        }
    }
    return -1_i32;
}
pub unsafe fn INI_Upsert_224(
    mut section: *const c_char,
    mut entry: *const c_char,
) -> i32 {
    let mut idx: i32 = (unsafe { INI_Find_223(section, entry) });
    if ((idx) >= (0)) {
        return idx;
    }
    if ((*INICount_222_get_mut()) >= (256)) {
        return -1_i32;
    }
    idx = (*INICount_222_get_mut()).postfix_inc();
    (unsafe {
        Copy_Name_80(
            (*INISection_218_get_mut())[(idx) as usize]
                .as_mut_ptr(),
            section,
            32,
        )
    });
    (unsafe {
        Copy_Name_80(
            (*INIEntry_219_get_mut())[(idx) as usize]
                .as_mut_ptr(),
            entry,
            64,
        )
    });
    (*INIValue_220_get_mut())[(idx) as usize] = 0;
    (*INITrig_221_get_mut())[(idx) as usize] =
        std::ptr::null_mut();
    return idx;
}
impl CCINIClass {
pub unsafe fn Get_Int(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: i32,
    ) -> i32 {
        let mut idx: i32 = (unsafe { INI_Find_223(section, entry) });
        return if ((idx) >= (0)) {
            (*INIValue_220_get_mut())[(idx) as usize]
        } else {
            defvalue
        };
    }
pub unsafe fn Put_Int(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut value: i32,
    ) {
        let mut idx: i32 = (unsafe { INI_Upsert_224(section, entry) });
        if ((idx) >= (0)) {
            (*INIValue_220_get_mut())[(idx) as usize] = value;
        }
    }
pub unsafe fn Get_TheaterType(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: TheaterType,
    ) -> TheaterType {
        return ((unsafe { CCINIClass::Get_Int(this, section, entry, (defvalue as i32)) })
            as TheaterType);
    }
pub unsafe fn Put_TheaterType(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut value: TheaterType,
    ) {
        (unsafe { CCINIClass::Put_Int(this, section, entry, (value as i32)) });
    }
pub unsafe fn Get_TriggerType(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
    ) -> *mut TriggerTypeClass {
        let mut idx: i32 = (unsafe { INI_Find_223(section, entry) });
        return if ((idx) >= (0)) {
            (*INITrig_221_get_mut())[(idx) as usize]
        } else {
            std::ptr::null_mut()
        };
    }
pub unsafe fn Put_TriggerType(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut value: *mut TriggerTypeClass,
    ) {
        let mut idx: i32 = (unsafe { INI_Upsert_224(section, entry) });
        if ((idx) >= (0)) {
            (*INITrig_221_get_mut())[(idx) as usize] = value;
        }
    }
pub unsafe fn Entry_Count(this: *const Self, mut section: *const c_char) -> i32 {
        let mut n: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (*INICount_222_get_mut())) {
                'for_body: {
                    if ((cnc_strcmp(
                        ((*INISection_218_get_mut())
                            [(i) as usize]
                            .as_mut_ptr())
                        .cast_const(),
                        section,
                    )) == (0))
                    {
                        n.postfix_inc();
                    }
                }
                i.postfix_inc();
            }
        }
        return n;
    }
pub unsafe fn Get_Entry(
        this: *const Self,
        mut section: *const c_char,
        mut index: i32,
    ) -> *const c_char {
        let mut n: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (*INICount_222_get_mut())) {
                'for_body: {
                    if ((cnc_strcmp(
                        ((*INISection_218_get_mut())
                            [(i) as usize]
                            .as_mut_ptr())
                        .cast_const(),
                        section,
                    )) != (0))
                    {
                        break 'for_body;
                    }
                    if ((n) == (index)) {
                        return ((*INIEntry_219_get_mut())
                            [(i) as usize]
                            .as_mut_ptr())
                        .cast_const();
                    }
                    n.postfix_inc();
                }
                i.postfix_inc();
            }
        }
        return c"".as_ptr();
    }
pub unsafe fn Get_UUBlock(
        this: *const Self,
        mut section: *const c_char,
        mut buffer: *mut c_void,
        mut size: i32,
    ) -> i32 {
        if ((cnc_strcmp(
            section,
            ((*UUSection_227_get_mut()).as_mut_ptr())
                .cast_const(),
        )) != (0))
            || (!(!(buffer).is_null()))
        {
            return 0;
        }
        let mut n: i32 = if ((*UULen_226_get_mut()) < (size)) {
            (*UULen_226_get_mut())
        } else {
            size
        };
        if ((n) > (0)) {
            {
                let mut __tmp_14 = { (n as usize) };
                if __tmp_14 != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        ((*UUData_225_get_mut()).as_mut_ptr()
                            as *const c_void),
                        buffer,
                        __tmp_14,
                    )
                }
                buffer
            };
        }
        return n;
    }
pub unsafe fn Put_UUBlock(
        this: *mut Self,
        mut section: *const c_char,
        mut buffer: *const c_void,
        mut len: i32,
    ) {
        (unsafe {
            let _dst: *mut c_char =
                (*UUSection_227_get_mut()).as_mut_ptr();
            let _cap: i32 = (::std::mem::size_of::<[c_char; 64]>() as i32);
            Copy_Name_80(_dst, section, _cap)
        });
        (*UULen_226_get_mut()) =
            if ((len) > (32768)) { 32768 } else { len };
        if (!(buffer).is_null())
            && ((*UULen_226_get_mut()) > (0))
        {
            {
                let mut __tmp_15 =
                    { ((*UULen_226_get_mut()) as usize) };
                if __tmp_15 != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        buffer,
                        ((*UUData_225_get_mut()).as_mut_ptr()
                            as *mut c_void),
                        __tmp_15,
                    )
                }
                ((*UUData_225_get_mut()).as_mut_ptr()
                    as *mut c_void)
            };
        }
    }
pub unsafe fn Clear(this: *mut Self, mut section: *const c_char) {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*INICount_222_get_mut())) {
            if ((cnc_strcmp(
                ((*INISection_218_get_mut())[(i) as usize]
                    .as_mut_ptr())
                .cast_const(),
                section,
            )) == (0))
            {
                {
                    let mut j: i32 = i;
                    'loop__29: while (((j) + (1))
                        < (*INICount_222_get_mut()))
                    {
                        'for_body: {
                            (unsafe {
                                let _dst: *mut c_char = (*INISection_218_get_mut())[(j) as usize]
                                    .as_mut_ptr();
                                let _src: *const c_char = ((*INISection_218_get_mut())[((j) + (1)) as usize]
                                    .as_mut_ptr())
                                .cast_const();
                                Copy_Name_80(_dst, _src, 32)
                            });
                            (unsafe {
                                let _dst: *mut c_char =
                                    (*INIEntry_219_get_mut())
                                        [(j) as usize]
                                        .as_mut_ptr();
                                let _src: *const c_char = ((*INIEntry_219_get_mut())[((j) + (1)) as usize]
                                    .as_mut_ptr())
                                .cast_const();
                                Copy_Name_80(_dst, _src, 64)
                            });
                            (*INIValue_220_get_mut())
                                [(j) as usize] =
                                (*INIValue_220_get_mut())
                                    [((j) + (1)) as usize];
                            (*INITrig_221_get_mut())
                                [(j) as usize] =
                                (*INITrig_221_get_mut())
                                    [((j) + (1)) as usize];
                        }
                        j.postfix_inc();
                    }
                }
                (*INICount_222_get_mut()).postfix_dec();
            } else {
                i.postfix_inc();
            }
        }
    }
pub unsafe fn Stub_Set_Int(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut value: i32,
    ) {
        (unsafe { CCINIClass::Put_Int(this, section, entry, value) });
    }
pub unsafe fn Stub_Set_Entry(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut trigger: *mut TriggerTypeClass,
    ) {
        let mut idx: i32 = (unsafe { INI_Upsert_224(section, entry) });
        if ((idx) >= (0)) {
            (*INITrig_221_get_mut())[(idx) as usize] = trigger;
        }
    }
pub unsafe fn Stub_Set_UUBlock(
        this: *mut Self,
        mut section: *const c_char,
        mut data: *const u8,
        mut len: i32,
    ) {
        (unsafe { CCINIClass::Put_UUBlock(this, section, (data as *const c_void), len) });
    }
pub unsafe fn Stub_Count(this: *const Self) -> i32 {
        return (*INICount_222_get_mut());
    }
pub unsafe fn Stub_Int_At(this: *const Self, mut index: i32) -> i32 {
        return if (((index) >= (0))
            && ((index) < (*INICount_222_get_mut())))
        {
            (*INIValue_220_get_mut())[(index) as usize]
        } else {
            0
        };
    }
pub unsafe fn Stub_Get_Int(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: i32,
    ) -> i32 {
        return (unsafe { CCINIClass::Get_Int(this, section, entry, defvalue) });
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UUData_225_SyncCell<T>(T);
impl<T> std::ops::Deref for UUData_225_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UUData_225_SyncCell<T> {}
unsafe impl<T> Send for UUData_225_SyncCell<T> {}

unsafe fn __static_init_UUData_225() -> UUData_225_SyncCell<[u8; 32768]> {
    UUData_225_SyncCell(unsafe {  [0_u8; 32768] 
    })
}

/// The static, initialised exactly once.
pub static UUData_225: std::sync::OnceLock<UUData_225_SyncCell<[u8; 32768]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UUData_225_get() -> &'static [u8; 32768] {
    &UUData_225.get_or_init(|| unsafe { __static_init_UUData_225() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UUData_225_get_mut() -> &'static mut [u8; 32768] {
    let cell = UUData_225.get_or_init(|| unsafe { __static_init_UUData_225() });
    &mut (*(cell as *const UUData_225_SyncCell<[u8; 32768]> as *mut UUData_225_SyncCell<[u8; 32768]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UULen_226_SyncCell<T>(T);
impl<T> std::ops::Deref for UULen_226_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UULen_226_SyncCell<T> {}
unsafe impl<T> Send for UULen_226_SyncCell<T> {}

unsafe fn __static_init_UULen_226() -> UULen_226_SyncCell<i32> {
    UULen_226_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static UULen_226: std::sync::OnceLock<UULen_226_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UULen_226_get() -> &'static i32 {
    &UULen_226.get_or_init(|| unsafe { __static_init_UULen_226() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UULen_226_get_mut() -> &'static mut i32 {
    let cell = UULen_226.get_or_init(|| unsafe { __static_init_UULen_226() });
    &mut (*(cell as *const UULen_226_SyncCell<i32> as *mut UULen_226_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UUSection_227_SyncCell<T>(T);
impl<T> std::ops::Deref for UUSection_227_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UUSection_227_SyncCell<T> {}
unsafe impl<T> Send for UUSection_227_SyncCell<T> {}

unsafe fn __static_init_UUSection_227() -> UUSection_227_SyncCell<[c_char; 64]> {
    UUSection_227_SyncCell(unsafe {  [(0 as c_char); 64] 
    })
}

/// The static, initialised exactly once.
pub static UUSection_227: std::sync::OnceLock<UUSection_227_SyncCell<[c_char; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UUSection_227_get() -> &'static [c_char; 64] {
    &UUSection_227.get_or_init(|| unsafe { __static_init_UUSection_227() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UUSection_227_get_mut() -> &'static mut [c_char; 64] {
    let cell = UUSection_227.get_or_init(|| unsafe { __static_init_UUSection_227() });
    &mut (*(cell as *const UUSection_227_SyncCell<[c_char; 64]> as *mut UUSection_227_SyncCell<[c_char; 64]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _staging_buffer_82_SyncCell<T>(T);
impl<T> std::ops::Deref for _staging_buffer_82_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _staging_buffer_82_SyncCell<T> {}
unsafe impl<T> Send for _staging_buffer_82_SyncCell<T> {}

unsafe fn __static_init__staging_buffer_82() -> _staging_buffer_82_SyncCell<[c_char; 32000]> {
    _staging_buffer_82_SyncCell(unsafe {  [(0 as c_char); 32000] 
    })
}

/// The static, initialised exactly once.
pub static _staging_buffer_82: std::sync::OnceLock<_staging_buffer_82_SyncCell<[c_char; 32000]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _staging_buffer_82_get() -> &'static [c_char; 32000] {
    &_staging_buffer_82.get_or_init(|| unsafe { __static_init__staging_buffer_82() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _staging_buffer_82_get_mut() -> &'static mut [c_char; 32000] {
    let cell = _staging_buffer_82.get_or_init(|| unsafe { __static_init__staging_buffer_82() });
    &mut (*(cell as *const _staging_buffer_82_SyncCell<[c_char; 32000]> as *mut _staging_buffer_82_SyncCell<[c_char; 32000]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Scen_83_SyncCell<T>(T);
impl<T> std::ops::Deref for Scen_83_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Scen_83_SyncCell<T> {}
unsafe impl<T> Send for Scen_83_SyncCell<T> {}

unsafe fn __static_init_Scen_83() -> Scen_83_SyncCell<ScenarioClass> {
    Scen_83_SyncCell(unsafe { 
    {
        let mut __v: ScenarioClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Scen_83: std::sync::OnceLock<Scen_83_SyncCell<ScenarioClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Scen_83_get() -> &'static ScenarioClass {
    &Scen_83.get_or_init(|| unsafe { __static_init_Scen_83() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Scen_83_get_mut() -> &'static mut ScenarioClass {
    let cell = Scen_83.get_or_init(|| unsafe { __static_init_Scen_83() });
    &mut (*(cell as *const Scen_83_SyncCell<ScenarioClass> as *mut Scen_83_SyncCell<ScenarioClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Map_84_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Map_84_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Map_84_SyncCell<T> {}
unsafe impl<T> Send for Debug_Map_84_SyncCell<T> {}

unsafe fn __static_init_Debug_Map_84() -> Debug_Map_84_SyncCell<bool> {
    Debug_Map_84_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Map_84: std::sync::OnceLock<Debug_Map_84_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Map_84_get() -> &'static bool {
    &Debug_Map_84.get_or_init(|| unsafe { __static_init_Debug_Map_84() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Map_84_get_mut() -> &'static mut bool {
    let cell = Debug_Map_84.get_or_init(|| unsafe { __static_init_Debug_Map_84() });
    &mut (*(cell as *const Debug_Map_84_SyncCell<bool> as *mut Debug_Map_84_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Unshroud_85_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Unshroud_85_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Unshroud_85_SyncCell<T> {}
unsafe impl<T> Send for Debug_Unshroud_85_SyncCell<T> {}

unsafe fn __static_init_Debug_Unshroud_85() -> Debug_Unshroud_85_SyncCell<bool> {
    Debug_Unshroud_85_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Unshroud_85: std::sync::OnceLock<Debug_Unshroud_85_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Unshroud_85_get() -> &'static bool {
    &Debug_Unshroud_85.get_or_init(|| unsafe { __static_init_Debug_Unshroud_85() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Unshroud_85_get_mut() -> &'static mut bool {
    let cell = Debug_Unshroud_85.get_or_init(|| unsafe { __static_init_Debug_Unshroud_85() });
    &mut (*(cell as *const Debug_Unshroud_85_SyncCell<bool> as *mut Debug_Unshroud_85_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PassedProximity_86_SyncCell<T>(T);
impl<T> std::ops::Deref for PassedProximity_86_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PassedProximity_86_SyncCell<T> {}
unsafe impl<T> Send for PassedProximity_86_SyncCell<T> {}

unsafe fn __static_init_PassedProximity_86() -> PassedProximity_86_SyncCell<bool> {
    PassedProximity_86_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static PassedProximity_86: std::sync::OnceLock<PassedProximity_86_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PassedProximity_86_get() -> &'static bool {
    &PassedProximity_86.get_or_init(|| unsafe { __static_init_PassedProximity_86() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PassedProximity_86_get_mut() -> &'static mut bool {
    let cell = PassedProximity_86.get_or_init(|| unsafe { __static_init_PassedProximity_86() });
    &mut (*(cell as *const PassedProximity_86_SyncCell<bool> as *mut PassedProximity_86_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioInit_87_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioInit_87_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioInit_87_SyncCell<T> {}
unsafe impl<T> Send for ScenarioInit_87_SyncCell<T> {}

unsafe fn __static_init_ScenarioInit_87() -> ScenarioInit_87_SyncCell<i32> {
    ScenarioInit_87_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static ScenarioInit_87: std::sync::OnceLock<ScenarioInit_87_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_87_get() -> &'static i32 {
    &ScenarioInit_87.get_or_init(|| unsafe { __static_init_ScenarioInit_87() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_87_get_mut() -> &'static mut i32 {
    let cell = ScenarioInit_87.get_or_init(|| unsafe { __static_init_ScenarioInit_87() });
    &mut (*(cell as *const ScenarioInit_87_SyncCell<i32> as *mut ScenarioInit_87_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShareAllyVisibility_88_SyncCell<T>(T);
impl<T> std::ops::Deref for ShareAllyVisibility_88_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShareAllyVisibility_88_SyncCell<T> {}
unsafe impl<T> Send for ShareAllyVisibility_88_SyncCell<T> {}

unsafe fn __static_init_ShareAllyVisibility_88() -> ShareAllyVisibility_88_SyncCell<bool> {
    ShareAllyVisibility_88_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static ShareAllyVisibility_88: std::sync::OnceLock<ShareAllyVisibility_88_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShareAllyVisibility_88_get() -> &'static bool {
    &ShareAllyVisibility_88.get_or_init(|| unsafe { __static_init_ShareAllyVisibility_88() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShareAllyVisibility_88_get_mut() -> &'static mut bool {
    let cell = ShareAllyVisibility_88.get_or_init(|| unsafe { __static_init_ShareAllyVisibility_88() });
    &mut (*(cell as *const ShareAllyVisibility_88_SyncCell<bool> as *mut ShareAllyVisibility_88_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GlyphXClientSidebarWidthInLeptons_89_SyncCell<T>(T);
impl<T> std::ops::Deref for GlyphXClientSidebarWidthInLeptons_89_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GlyphXClientSidebarWidthInLeptons_89_SyncCell<T> {}
unsafe impl<T> Send for GlyphXClientSidebarWidthInLeptons_89_SyncCell<T> {}

unsafe fn __static_init_GlyphXClientSidebarWidthInLeptons_89() -> GlyphXClientSidebarWidthInLeptons_89_SyncCell<i32> {
    GlyphXClientSidebarWidthInLeptons_89_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static GlyphXClientSidebarWidthInLeptons_89: std::sync::OnceLock<GlyphXClientSidebarWidthInLeptons_89_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GlyphXClientSidebarWidthInLeptons_89_get() -> &'static i32 {
    &GlyphXClientSidebarWidthInLeptons_89.get_or_init(|| unsafe { __static_init_GlyphXClientSidebarWidthInLeptons_89() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GlyphXClientSidebarWidthInLeptons_89_get_mut() -> &'static mut i32 {
    let cell = GlyphXClientSidebarWidthInLeptons_89.get_or_init(|| unsafe { __static_init_GlyphXClientSidebarWidthInLeptons_89() });
    &mut (*(cell as *const GlyphXClientSidebarWidthInLeptons_89_SyncCell<i32> as *mut GlyphXClientSidebarWidthInLeptons_89_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WindowList_90_SyncCell<T>(T);
impl<T> std::ops::Deref for WindowList_90_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WindowList_90_SyncCell<T> {}
unsafe impl<T> Send for WindowList_90_SyncCell<T> {}

unsafe fn __static_init_WindowList_90() -> WindowList_90_SyncCell<[[i32; 9]; 9]> {
    WindowList_90_SyncCell(unsafe {  [[0_i32; 9]; 9] 
    })
}

/// The static, initialised exactly once.
pub static WindowList_90: std::sync::OnceLock<WindowList_90_SyncCell<[[i32; 9]; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WindowList_90_get() -> &'static [[i32; 9]; 9] {
    &WindowList_90.get_or_init(|| unsafe { __static_init_WindowList_90() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WindowList_90_get_mut() -> &'static mut [[i32; 9]; 9] {
    let cell = WindowList_90.get_or_init(|| unsafe { __static_init_WindowList_90() });
    &mut (*(cell as *const WindowList_90_SyncCell<[[i32; 9]; 9]> as *mut WindowList_90_SyncCell<[[i32; 9]; 9]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Window_91_SyncCell<T>(T);
impl<T> std::ops::Deref for Window_91_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Window_91_SyncCell<T> {}
unsafe impl<T> Send for Window_91_SyncCell<T> {}

unsafe fn __static_init_Window_91() -> Window_91_SyncCell<WindowNumberType> {
    Window_91_SyncCell(unsafe {  WindowNumberType_WINDOW_MAIN 
    })
}

/// The static, initialised exactly once.
pub static Window_91: std::sync::OnceLock<Window_91_SyncCell<WindowNumberType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Window_91_get() -> &'static WindowNumberType {
    &Window_91.get_or_init(|| unsafe { __static_init_Window_91() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Window_91_get_mut() -> &'static mut WindowNumberType {
    let cell = Window_91.get_or_init(|| unsafe { __static_init_Window_91() });
    &mut (*(cell as *const Window_91_SyncCell<WindowNumberType> as *mut Window_91_SyncCell<WindowNumberType>)).0
}
pub unsafe fn Change_Window_228(mut window: i32) {
    (*Stub_ChangeWindowCount_144_get_mut()).postfix_inc();
    (*Stub_ChangeWindowLast_145_get_mut()) = window;
}
pub unsafe fn Reset_Theater_Shapes_229() {
    (*Stub_ResetTheaterCount_146_get_mut()).postfix_inc();
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Session_92_SyncCell<T>(T);
impl<T> std::ops::Deref for Session_92_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Session_92_SyncCell<T> {}
unsafe impl<T> Send for Session_92_SyncCell<T> {}

unsafe fn __static_init_Session_92() -> Session_92_SyncCell<SessionClass> {
    Session_92_SyncCell(unsafe { 
        {
            let mut __v: SessionClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Session_92: std::sync::OnceLock<Session_92_SyncCell<SessionClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Session_92_get() -> &'static SessionClass {
    &Session_92.get_or_init(|| unsafe { __static_init_Session_92() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Session_92_get_mut() -> &'static mut SessionClass {
    let cell = Session_92.get_or_init(|| unsafe { __static_init_Session_92() });
    &mut (*(cell as *const Session_92_SyncCell<SessionClass> as *mut Session_92_SyncCell<SessionClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Rule_93_SyncCell<T>(T);
impl<T> std::ops::Deref for Rule_93_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Rule_93_SyncCell<T> {}
unsafe impl<T> Send for Rule_93_SyncCell<T> {}

unsafe fn __static_init_Rule_93() -> Rule_93_SyncCell<RulesClass> {
    Rule_93_SyncCell(unsafe { 
    {
        let mut __v: RulesClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Rule_93: std::sync::OnceLock<Rule_93_SyncCell<RulesClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Rule_93_get() -> &'static RulesClass {
    &Rule_93.get_or_init(|| unsafe { __static_init_Rule_93() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Rule_93_get_mut() -> &'static mut RulesClass {
    let cell = Rule_93.get_or_init(|| unsafe { __static_init_Rule_93() });
    &mut (*(cell as *const Rule_93_SyncCell<RulesClass> as *mut Rule_93_SyncCell<RulesClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Options_94_SyncCell<T>(T);
impl<T> std::ops::Deref for Options_94_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Options_94_SyncCell<T> {}
unsafe impl<T> Send for Options_94_SyncCell<T> {}

unsafe fn __static_init_Options_94() -> Options_94_SyncCell<OptionsClass> {
    Options_94_SyncCell(unsafe { 
        {
            let mut __v: OptionsClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Options_94: std::sync::OnceLock<Options_94_SyncCell<OptionsClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Options_94_get() -> &'static OptionsClass {
    &Options_94.get_or_init(|| unsafe { __static_init_Options_94() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Options_94_get_mut() -> &'static mut OptionsClass {
    let cell = Options_94.get_or_init(|| unsafe { __static_init_Options_94() });
    &mut (*(cell as *const Options_94_SyncCell<OptionsClass> as *mut Options_94_SyncCell<OptionsClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OutList_95_SyncCell<T>(T);
impl<T> std::ops::Deref for OutList_95_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OutList_95_SyncCell<T> {}
unsafe impl<T> Send for OutList_95_SyncCell<T> {}

unsafe fn __static_init_OutList_95() -> OutList_95_SyncCell<EventListClass> {
    OutList_95_SyncCell(unsafe { 
        {
            let mut __v: EventListClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static OutList_95: std::sync::OnceLock<OutList_95_SyncCell<EventListClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OutList_95_get() -> &'static EventListClass {
    &OutList_95.get_or_init(|| unsafe { __static_init_OutList_95() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OutList_95_get_mut() -> &'static mut EventListClass {
    let cell = OutList_95.get_or_init(|| unsafe { __static_init_OutList_95() });
    &mut (*(cell as *const OutList_95_SyncCell<EventListClass> as *mut OutList_95_SyncCell<EventListClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ChronalVortex_96_SyncCell<T>(T);
impl<T> std::ops::Deref for ChronalVortex_96_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ChronalVortex_96_SyncCell<T> {}
unsafe impl<T> Send for ChronalVortex_96_SyncCell<T> {}

unsafe fn __static_init_ChronalVortex_96() -> ChronalVortex_96_SyncCell<ChronalVortexClass> {
    ChronalVortex_96_SyncCell(unsafe { 
        {
            let mut __v: ChronalVortexClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ChronalVortex_96: std::sync::OnceLock<ChronalVortex_96_SyncCell<ChronalVortexClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ChronalVortex_96_get() -> &'static ChronalVortexClass {
    &ChronalVortex_96.get_or_init(|| unsafe { __static_init_ChronalVortex_96() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ChronalVortex_96_get_mut() -> &'static mut ChronalVortexClass {
    let cell = ChronalVortex_96.get_or_init(|| unsafe { __static_init_ChronalVortex_96() });
    &mut (*(cell as *const ChronalVortex_96_SyncCell<ChronalVortexClass> as *mut ChronalVortex_96_SyncCell<ChronalVortexClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KeyboardObj_230_SyncCell<T>(T);
impl<T> std::ops::Deref for KeyboardObj_230_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KeyboardObj_230_SyncCell<T> {}
unsafe impl<T> Send for KeyboardObj_230_SyncCell<T> {}

unsafe fn __static_init_KeyboardObj_230() -> KeyboardObj_230_SyncCell<KeyboardClass> {
    KeyboardObj_230_SyncCell(unsafe { 
        {
            let mut __v: KeyboardClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static KeyboardObj_230: std::sync::OnceLock<KeyboardObj_230_SyncCell<KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KeyboardObj_230_get() -> &'static KeyboardClass {
    &KeyboardObj_230.get_or_init(|| unsafe { __static_init_KeyboardObj_230() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KeyboardObj_230_get_mut() -> &'static mut KeyboardClass {
    let cell = KeyboardObj_230.get_or_init(|| unsafe { __static_init_KeyboardObj_230() });
    &mut (*(cell as *const KeyboardObj_230_SyncCell<KeyboardClass> as *mut KeyboardObj_230_SyncCell<KeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Keyboard_97_SyncCell<T>(T);
impl<T> std::ops::Deref for Keyboard_97_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Keyboard_97_SyncCell<T> {}
unsafe impl<T> Send for Keyboard_97_SyncCell<T> {}

unsafe fn __static_init_Keyboard_97() -> Keyboard_97_SyncCell<*mut KeyboardClass> {
    Keyboard_97_SyncCell(unsafe { 
        (&raw mut (*KeyboardObj_230_get_mut())
            as *mut KeyboardClass)
    
    })
}

/// The static, initialised exactly once.
pub static Keyboard_97: std::sync::OnceLock<Keyboard_97_SyncCell<*mut KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_97_get() -> &'static *mut KeyboardClass {
    &Keyboard_97.get_or_init(|| unsafe { __static_init_Keyboard_97() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_97_get_mut() -> &'static mut *mut KeyboardClass {
    let cell = Keyboard_97.get_or_init(|| unsafe { __static_init_Keyboard_97() });
    &mut (*(cell as *const Keyboard_97_SyncCell<*mut KeyboardClass> as *mut Keyboard_97_SyncCell<*mut KeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Buttons_98_SyncCell<T>(T);
impl<T> std::ops::Deref for Buttons_98_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Buttons_98_SyncCell<T> {}
unsafe impl<T> Send for Buttons_98_SyncCell<T> {}

unsafe fn __static_init_Buttons_98() -> Buttons_98_SyncCell<*mut GadgetClass> {
    Buttons_98_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static Buttons_98: std::sync::OnceLock<Buttons_98_SyncCell<*mut GadgetClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Buttons_98_get() -> &'static *mut GadgetClass {
    &Buttons_98.get_or_init(|| unsafe { __static_init_Buttons_98() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Buttons_98_get_mut() -> &'static mut *mut GadgetClass {
    let cell = Buttons_98.get_or_init(|| unsafe { __static_init_Buttons_98() });
    &mut (*(cell as *const Buttons_98_SyncCell<*mut GadgetClass> as *mut Buttons_98_SyncCell<*mut GadgetClass>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Map_136_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_136_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_136_SyncCell<T> {}
unsafe impl<T> Send for Map_136_SyncCell<T> {}

unsafe fn __static_init_Map_136() -> Map_136_SyncCell<DisplayClass> {
    Map_136_SyncCell(unsafe { 
    {
        let mut __v: DisplayClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Map_136: std::sync::OnceLock<Map_136_SyncCell<DisplayClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_136_get() -> &'static DisplayClass {
    &Map_136.get_or_init(|| unsafe { __static_init_Map_136() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_136_get_mut() -> &'static mut DisplayClass {
    let cell = Map_136.get_or_init(|| unsafe { __static_init_Map_136() });
    &mut (*(cell as *const Map_136_SyncCell<DisplayClass> as *mut Map_136_SyncCell<DisplayClass>)).0
}

pub unsafe fn Stub_Reset_Recorders_231() {
    (*Stub_MouseX_99_get_mut()) = 0;
    (*Stub_MouseY_100_get_mut()) = 0;
    (*Stub_ShiftDown_101_get_mut()) = 0;
    (*Stub_TargetLegalFlag_102_get_mut()) = 0;
    (*Stub_AsObjectPtr_103_get_mut()) = std::ptr::null_mut();
    (*Stub_TypeInitCount_104_get_mut()) = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*Stub_TypeInitLast_137_get_mut())
                    [(i) as usize] = 0;
            }
            i.postfix_inc();
        }
    }
    (*Stub_HideMouseCount_138_get_mut()) = 0;
    (*Stub_ShowMouseCount_139_get_mut()) = 0;
    (*Stub_SpeakCount_140_get_mut()) = 0;
    (*Stub_SpeakLast_141_get_mut()) = 0;
    (*Stub_GlyphXCount_142_get_mut()) = 0;
    (*Stub_GlyphXChecksum_143_get_mut()) = 0;
    (*Stub_ChangeWindowCount_144_get_mut()) = 0;
    (*Stub_ChangeWindowLast_145_get_mut()) = 0;
    (*Stub_ResetTheaterCount_146_get_mut()) = 0;
    (*Stub_PaletteBuildCount_147_get_mut()) = 0;
    (*Stub_RetrieveCount_148_get_mut()) = 0;
    (*Stub_LastRetrieveName_149_get_mut())[(0) as usize] =
        (0 as c_char);
    (*Stub_LoadAllocCount_150_get_mut()) = 0;
    (*Stub_FindOrMakeCount_151_get_mut()) = 0;
    (*Stub_UnselectAllCount_152_get_mut()) = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (32)) {
            'for_body: {
                (*Stub_BenchCounts_153_get_mut())
                    [(i) as usize] = 0;
            }
            i.postfix_inc();
        }
    }
    (*Stub_RandomIndex_154_get_mut()) = 0;
    (*Stub_RandomValueCount_156_get_mut()) = 0;
    (*Stub_StringWidthPerChar_157_get_mut()) = 8;
    (*Stub_StringWidthOverride_158_get_mut()) = -1_i32;
    (*Stub_DrawShapeCount_159_get_mut()) = 0;
    (*Stub_DrawShapeLastNum_160_get_mut()) = 0;
    (*Stub_DrawShapeLastX_161_get_mut()) = 0;
    (*Stub_DrawShapeLastY_162_get_mut()) = 0;
    (*Stub_DrawShapeLastWindow_163_get_mut()) = 0;
    (*Stub_DrawShapeLastFlags_164_get_mut()) = 0;
    (*INICount_222_get_mut()) = 0;
    (*UULen_226_get_mut()) = 0;
    (*UUSection_227_get_mut())[(0) as usize] =
        (0 as c_char);
    (*TriggerPoolCount_202_get_mut()) = 0;
    (unsafe {
        EventListClass::Stub_Reset(
            &raw mut (*OutList_95_get_mut()),
        )
    });
    (*ChronalVortex_96_get_mut()).SetRedrawCount = 0;
    (*ChronalVortex_96_get_mut()).RenderCount = 0;
    (*Options_94_get_mut()).FixupCount = 0;
    (*KeyboardObj_230_get_mut()).MouseQX = 0;
    (*KeyboardObj_230_get_mut()).MouseQY = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (64)) {
            'for_body: {
                (*SmudgeStubTable_193_get_mut())
                    [(i) as usize]
                    .IsBib = false;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (64)) {
            'for_body: {
                (*OverlayStubTable_192_get_mut())
                    [(i) as usize]
                    .IsWall = false;
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn Stub_Recorder_Snapshot_232(mut out: *mut i64, mut len: i32) -> i32 {
    let mut vals: [i64; 64] = [0_i64; 64];
    let mut n: i32 = 0;
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_MouseX_99_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_MouseY_100_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_ShiftDown_101_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_TargetLegalFlag_102_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_TypeInitCount_104_get_mut()) as i64);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                vals[(n.postfix_inc()) as usize] =
                    ((*Stub_TypeInitLast_137_get_mut())
                        [(i) as usize] as i64);
            }
            i.postfix_inc();
        }
    }
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_HideMouseCount_138_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_ShowMouseCount_139_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_SpeakCount_140_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_SpeakLast_141_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_GlyphXCount_142_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_GlyphXChecksum_143_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_ChangeWindowCount_144_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_ChangeWindowLast_145_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_ResetTheaterCount_146_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_PaletteBuildCount_147_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_RetrieveCount_148_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_LoadAllocCount_150_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_FindOrMakeCount_151_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_UnselectAllCount_152_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_BenchCounts_153_get_mut())
            [(BenchType_BENCH_TACTICAL) as usize] as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_BenchCounts_153_get_mut())
            [(BenchType_BENCH_OBJECTS) as usize] as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_BenchCounts_153_get_mut())
            [(BenchType_BENCH_SHROUD) as usize] as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*ChronalVortex_96_get_mut()).SetRedrawCount as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*ChronalVortex_96_get_mut()).RenderCount as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Options_94_get_mut()).FixupCount as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*OutList_95_get_mut()).AddCount as i64);
    vals[(n.postfix_inc()) as usize] = ((*OutList_95_get_mut())
        .Last
        .Type as i64);
    vals[(n.postfix_inc()) as usize] = (*OutList_95_get_mut())
        .Last
        .Param1;
    vals[(n.postfix_inc()) as usize] = (*OutList_95_get_mut())
        .Last
        .Param2;
    vals[(n.postfix_inc()) as usize] =
        ((!((*Stub_AsObjectPtr_103_get_mut()).is_null()))
            as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_RandomIndex_154_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_DrawShapeCount_159_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_DrawShapeLastNum_160_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_DrawShapeLastX_161_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_DrawShapeLastY_162_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_DrawShapeLastWindow_163_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_DrawShapeLastFlags_164_get_mut()) as i64);
    let mut m: i32 = if ((n) < (len)) { n } else { len };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (m)) {
            'for_body: {
                (*out.offset((i) as isize)) = vals[(i) as usize];
            }
            i.postfix_inc();
        }
    }
    return n;
}
pub unsafe fn Stub_INI_Snapshot_233(mut out: *mut i64, mut len: i32) -> i32 {
    let mut n: i32 = 0;
    if ((len) < (1)) {
        return ((1) + ((*INICount_222_get_mut()) * (4)));
    }
    (*out.offset((n.postfix_inc()) as isize)) =
        ((*INICount_222_get_mut()) as i64);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*INICount_222_get_mut()))
            && (((n) + (3)) < (len))
        {
            'for_body: {
                let mut h1: i64 = 0_i64;
                let mut h2: i64 = 0_i64;
                {
                    let mut p: *const c_char =
                        ((*INISection_218_get_mut())
                            [(i) as usize]
                            .as_mut_ptr())
                        .cast_const();
                    'loop__30: while ((*p) != 0) {
                        'for_body_19: {
                            h1 = (((h1) * (31_i64)) + (((*p) as u8) as i64));
                        }
                        p.postfix_inc();
                    }
                }
                {
                    let mut p: *const c_char =
                        ((*INIEntry_219_get_mut())
                            [(i) as usize]
                            .as_mut_ptr())
                        .cast_const();
                    'loop__31: while ((*p) != 0) {
                        'for_body_20: {
                            h2 = (((h2) * (31_i64)) + (((*p) as u8) as i64));
                        }
                        p.postfix_inc();
                    }
                }
                (*out.offset((n.postfix_inc()) as isize)) = h1;
                (*out.offset((n.postfix_inc()) as isize)) = h2;
                (*out.offset((n.postfix_inc()) as isize)) =
                    ((*INIValue_220_get_mut())[(i) as usize]
                        as i64);
                (*out.offset((n.postfix_inc()) as isize)) =
                    (if !((*INITrig_221_get_mut())
                        [(i) as usize])
                        .is_null()
                    {
                        (*(*INITrig_221_get_mut())
                            [(i) as usize])
                            .Id
                    } else {
                        -1_i32
                    } as i64);
            }
            i.postfix_inc();
        }
    }
    (*out.offset((n.postfix_inc()) as isize)) =
        ((*UULen_226_get_mut()) as i64);
    let mut hu: i64 = 0_i64;
    {
        let mut p: *const c_char =
            ((*UUSection_227_get_mut()).as_mut_ptr())
                .cast_const();
        'loop_: while ((*p) != 0) {
            'for_body: {
                hu = (((hu) * (31_i64)) + (((*p) as u8) as i64));
            }
            p.postfix_inc();
        }
    }
    (*out.offset((n.postfix_inc()) as isize)) = hu;
    {
        let mut i: i32 = 0;
        'loop_: while (((i) < (*UULen_226_get_mut()))
            && ((i) < (64)))
            && ((n) < (len))
        {
            'for_body: {
                (*out.offset((n.postfix_inc()) as isize)) =
                    ((*UUData_225_get_mut())[(i) as usize]
                        as i64);
            }
            i.postfix_inc();
        }
    }
    return n;
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _Kbd_106_SyncCell<T>(T);
impl<T> std::ops::Deref for _Kbd_106_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _Kbd_106_SyncCell<T> {}
unsafe impl<T> Send for _Kbd_106_SyncCell<T> {}

unsafe fn __static_init__Kbd_106() -> _Kbd_106_SyncCell<*mut KeyboardClass> {
    _Kbd_106_SyncCell(unsafe { 
        (&raw mut (*KeyboardObj_230_get_mut())
            as *mut KeyboardClass)
    
    })
}

/// The static, initialised exactly once.
pub static _Kbd_106: std::sync::OnceLock<_Kbd_106_SyncCell<*mut KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _Kbd_106_get() -> &'static *mut KeyboardClass {
    &_Kbd_106.get_or_init(|| unsafe { __static_init__Kbd_106() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _Kbd_106_get_mut() -> &'static mut *mut KeyboardClass {
    let cell = _Kbd_106.get_or_init(|| unsafe { __static_init__Kbd_106() });
    &mut (*(cell as *const _Kbd_106_SyncCell<*mut KeyboardClass> as *mut _Kbd_106_SyncCell<*mut KeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Waypoint_107_SyncCell<T>(T);
impl<T> std::ops::Deref for Waypoint_107_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Waypoint_107_SyncCell<T> {}
unsafe impl<T> Send for Waypoint_107_SyncCell<T> {}

unsafe fn __static_init_Waypoint_107() -> Waypoint_107_SyncCell<[i16; 28]> {
    Waypoint_107_SyncCell(unsafe {  [0_i16; 28] 
    })
}

/// The static, initialised exactly once.
pub static Waypoint_107: std::sync::OnceLock<Waypoint_107_SyncCell<[i16; 28]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Waypoint_107_get() -> &'static [i16; 28] {
    &Waypoint_107.get_or_init(|| unsafe { __static_init_Waypoint_107() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Waypoint_107_get_mut() -> &'static mut [i16; 28] {
    let cell = Waypoint_107.get_or_init(|| unsafe { __static_init_Waypoint_107() });
    &mut (*(cell as *const Waypoint_107_SyncCell<[i16; 28]> as *mut Waypoint_107_SyncCell<[i16; 28]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Views_108_SyncCell<T>(T);
impl<T> std::ops::Deref for Views_108_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Views_108_SyncCell<T> {}
unsafe impl<T> Send for Views_108_SyncCell<T> {}

unsafe fn __static_init_Views_108() -> Views_108_SyncCell<[i16; 4]> {
    Views_108_SyncCell(unsafe {  [0_i16; 4] 
    })
}

/// The static, initialised exactly once.
pub static Views_108: std::sync::OnceLock<Views_108_SyncCell<[i16; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Views_108_get() -> &'static [i16; 4] {
    &Views_108.get_or_init(|| unsafe { __static_init_Views_108() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Views_108_get_mut() -> &'static mut [i16; 4] {
    let cell = Views_108.get_or_init(|| unsafe { __static_init_Views_108() });
    &mut (*(cell as *const Views_108_SyncCell<[i16; 4]> as *mut Views_108_SyncCell<[i16; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CellTriggers_109_SyncCell<T>(T);
impl<T> std::ops::Deref for CellTriggers_109_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CellTriggers_109_SyncCell<T> {}
unsafe impl<T> Send for CellTriggers_109_SyncCell<T> {}

unsafe fn __static_init_CellTriggers_109() -> CellTriggers_109_SyncCell<DynamicVectorClass_TriggerClass_ptr_> {
    CellTriggers_109_SyncCell(unsafe { 
        {
            let mut __v: DynamicVectorClass_TriggerClass_ptr_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static CellTriggers_109: std::sync::OnceLock<CellTriggers_109_SyncCell<DynamicVectorClass_TriggerClass_ptr_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CellTriggers_109_get() -> &'static DynamicVectorClass_TriggerClass_ptr_ {
    &CellTriggers_109.get_or_init(|| unsafe { __static_init_CellTriggers_109() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CellTriggers_109_get_mut() -> &'static mut DynamicVectorClass_TriggerClass_ptr_ {
    let cell = CellTriggers_109.get_or_init(|| unsafe { __static_init_CellTriggers_109() });
    &mut (*(cell as *const CellTriggers_109_SyncCell<DynamicVectorClass_TriggerClass_ptr_> as *mut CellTriggers_109_SyncCell<DynamicVectorClass_TriggerClass_ptr_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Messages_110_SyncCell<T>(T);
impl<T> std::ops::Deref for Messages_110_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Messages_110_SyncCell<T> {}
unsafe impl<T> Send for Messages_110_SyncCell<T> {}

unsafe fn __static_init_Messages_110() -> Messages_110_SyncCell<MessageListClass> {
    Messages_110_SyncCell(unsafe { 
        {
            let mut __v: MessageListClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Messages_110: std::sync::OnceLock<Messages_110_SyncCell<MessageListClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Messages_110_get() -> &'static MessageListClass {
    &Messages_110.get_or_init(|| unsafe { __static_init_Messages_110() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Messages_110_get_mut() -> &'static mut MessageListClass {
    let cell = Messages_110.get_or_init(|| unsafe { __static_init_Messages_110() });
    &mut (*(cell as *const Messages_110_SyncCell<MessageListClass> as *mut Messages_110_SyncCell<MessageListClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameToPlay_111_SyncCell<T>(T);
impl<T> std::ops::Deref for GameToPlay_111_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameToPlay_111_SyncCell<T> {}
unsafe impl<T> Send for GameToPlay_111_SyncCell<T> {}

unsafe fn __static_init_GameToPlay_111() -> GameToPlay_111_SyncCell<GameType> {
    GameToPlay_111_SyncCell(unsafe {  GameType_GAME_NORMAL 
    })
}

/// The static, initialised exactly once.
pub static GameToPlay_111: std::sync::OnceLock<GameToPlay_111_SyncCell<GameType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameToPlay_111_get() -> &'static GameType {
    &GameToPlay_111.get_or_init(|| unsafe { __static_init_GameToPlay_111() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameToPlay_111_get_mut() -> &'static mut GameType {
    let cell = GameToPlay_111.get_or_init(|| unsafe { __static_init_GameToPlay_111() });
    &mut (*(cell as *const GameToPlay_111_SyncCell<GameType> as *mut GameToPlay_111_SyncCell<GameType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontHeight_112_SyncCell<T>(T);
impl<T> std::ops::Deref for FontHeight_112_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontHeight_112_SyncCell<T> {}
unsafe impl<T> Send for FontHeight_112_SyncCell<T> {}

unsafe fn __static_init_FontHeight_112() -> FontHeight_112_SyncCell<i32> {
    FontHeight_112_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static FontHeight_112: std::sync::OnceLock<FontHeight_112_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontHeight_112_get() -> &'static i32 {
    &FontHeight_112.get_or_init(|| unsafe { __static_init_FontHeight_112() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontHeight_112_get_mut() -> &'static mut i32 {
    let cell = FontHeight_112.get_or_init(|| unsafe { __static_init_FontHeight_112() });
    &mut (*(cell as *const FontHeight_112_SyncCell<i32> as *mut FontHeight_112_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShapeBufferSize_113_SyncCell<T>(T);
impl<T> std::ops::Deref for ShapeBufferSize_113_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShapeBufferSize_113_SyncCell<T> {}
unsafe impl<T> Send for ShapeBufferSize_113_SyncCell<T> {}

unsafe fn __static_init_ShapeBufferSize_113() -> ShapeBufferSize_113_SyncCell<i32> {
    ShapeBufferSize_113_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static ShapeBufferSize_113: std::sync::OnceLock<ShapeBufferSize_113_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShapeBufferSize_113_get() -> &'static i32 {
    &ShapeBufferSize_113.get_or_init(|| unsafe { __static_init_ShapeBufferSize_113() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShapeBufferSize_113_get_mut() -> &'static mut i32 {
    let cell = ShapeBufferSize_113.get_or_init(|| unsafe { __static_init_ShapeBufferSize_113() });
    &mut (*(cell as *const ShapeBufferSize_113_SyncCell<i32> as *mut ShapeBufferSize_113_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CachedIconsDrawn_114_SyncCell<T>(T);
impl<T> std::ops::Deref for CachedIconsDrawn_114_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CachedIconsDrawn_114_SyncCell<T> {}
unsafe impl<T> Send for CachedIconsDrawn_114_SyncCell<T> {}

unsafe fn __static_init_CachedIconsDrawn_114() -> CachedIconsDrawn_114_SyncCell<i32> {
    CachedIconsDrawn_114_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static CachedIconsDrawn_114: std::sync::OnceLock<CachedIconsDrawn_114_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CachedIconsDrawn_114_get() -> &'static i32 {
    &CachedIconsDrawn_114.get_or_init(|| unsafe { __static_init_CachedIconsDrawn_114() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CachedIconsDrawn_114_get_mut() -> &'static mut i32 {
    let cell = CachedIconsDrawn_114.get_or_init(|| unsafe { __static_init_CachedIconsDrawn_114() });
    &mut (*(cell as *const CachedIconsDrawn_114_SyncCell<i32> as *mut CachedIconsDrawn_114_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnCachedIconsDrawn_115_SyncCell<T>(T);
impl<T> std::ops::Deref for UnCachedIconsDrawn_115_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnCachedIconsDrawn_115_SyncCell<T> {}
unsafe impl<T> Send for UnCachedIconsDrawn_115_SyncCell<T> {}

unsafe fn __static_init_UnCachedIconsDrawn_115() -> UnCachedIconsDrawn_115_SyncCell<i32> {
    UnCachedIconsDrawn_115_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static UnCachedIconsDrawn_115: std::sync::OnceLock<UnCachedIconsDrawn_115_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnCachedIconsDrawn_115_get() -> &'static i32 {
    &UnCachedIconsDrawn_115.get_or_init(|| unsafe { __static_init_UnCachedIconsDrawn_115() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnCachedIconsDrawn_115_get_mut() -> &'static mut i32 {
    let cell = UnCachedIconsDrawn_115.get_or_init(|| unsafe { __static_init_UnCachedIconsDrawn_115() });
    &mut (*(cell as *const UnCachedIconsDrawn_115_SyncCell<i32> as *mut UnCachedIconsDrawn_115_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OverlappedVideoBlits_116_SyncCell<T>(T);
impl<T> std::ops::Deref for OverlappedVideoBlits_116_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OverlappedVideoBlits_116_SyncCell<T> {}
unsafe impl<T> Send for OverlappedVideoBlits_116_SyncCell<T> {}

unsafe fn __static_init_OverlappedVideoBlits_116() -> OverlappedVideoBlits_116_SyncCell<i32> {
    OverlappedVideoBlits_116_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static OverlappedVideoBlits_116: std::sync::OnceLock<OverlappedVideoBlits_116_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OverlappedVideoBlits_116_get() -> &'static i32 {
    &OverlappedVideoBlits_116.get_or_init(|| unsafe { __static_init_OverlappedVideoBlits_116() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OverlappedVideoBlits_116_get_mut() -> &'static mut i32 {
    let cell = OverlappedVideoBlits_116.get_or_init(|| unsafe { __static_init_OverlappedVideoBlits_116() });
    &mut (*(cell as *const OverlappedVideoBlits_116_SyncCell<i32> as *mut OverlappedVideoBlits_116_SyncCell<i32>)).0
}
impl TriggerClass {
pub unsafe fn Get_Name(this: *const Self) -> *const c_char {
        (unsafe {
            cnc_snprintf_trig(
                (*buf_234_get_mut()).as_mut_ptr()
                    as *mut c_char,
                ::std::mem::size_of::<[c_char; 32]>() as usize,
                ((*this).Id),
            )
        });
        return ((*buf_234_get_mut()).as_mut_ptr())
            .cast_const();
    }
pub unsafe fn As_Pointer(mut name: *const c_char) -> *mut TriggerClass {
        let mut r: *mut TriggerClass =
            (&mut (*pool_235_get_mut())
                [((*next_236_get_mut()) & (63)) as usize]
                as *mut TriggerClass);
        (*next_236_get_mut()).postfix_inc();
        return (r);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct buf_234_SyncCell<T>(T);
impl<T> std::ops::Deref for buf_234_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for buf_234_SyncCell<T> {}
unsafe impl<T> Send for buf_234_SyncCell<T> {}

unsafe fn __static_init_buf_234() -> buf_234_SyncCell<[c_char; 32]> {
    buf_234_SyncCell(unsafe {  [(0 as c_char); 32] 
    })
}

/// The static, initialised exactly once.
pub static buf_234: std::sync::OnceLock<buf_234_SyncCell<[c_char; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn buf_234_get() -> &'static [c_char; 32] {
    &buf_234.get_or_init(|| unsafe { __static_init_buf_234() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn buf_234_get_mut() -> &'static mut [c_char; 32] {
    let cell = buf_234.get_or_init(|| unsafe { __static_init_buf_234() });
    &mut (*(cell as *const buf_234_SyncCell<[c_char; 32]> as *mut buf_234_SyncCell<[c_char; 32]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct pool_235_SyncCell<T>(T);
impl<T> std::ops::Deref for pool_235_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for pool_235_SyncCell<T> {}
unsafe impl<T> Send for pool_235_SyncCell<T> {}

unsafe fn __static_init_pool_235() -> pool_235_SyncCell<[TriggerClass; 64]> {
    pool_235_SyncCell(unsafe { 
        std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: TriggerClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static pool_235: std::sync::OnceLock<pool_235_SyncCell<[TriggerClass; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn pool_235_get() -> &'static [TriggerClass; 64] {
    &pool_235.get_or_init(|| unsafe { __static_init_pool_235() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn pool_235_get_mut() -> &'static mut [TriggerClass; 64] {
    let cell = pool_235.get_or_init(|| unsafe { __static_init_pool_235() });
    &mut (*(cell as *const pool_235_SyncCell<[TriggerClass; 64]> as *mut pool_235_SyncCell<[TriggerClass; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct next_236_SyncCell<T>(T);
impl<T> std::ops::Deref for next_236_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for next_236_SyncCell<T> {}
unsafe impl<T> Send for next_236_SyncCell<T> {}

unsafe fn __static_init_next_236() -> next_236_SyncCell<i32> {
    next_236_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static next_236: std::sync::OnceLock<next_236_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn next_236_get() -> &'static i32 {
    &next_236.get_or_init(|| unsafe { __static_init_next_236() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn next_236_get_mut() -> &'static mut i32 {
    let cell = next_236.get_or_init(|| unsafe { __static_init_next_236() });
    &mut (*(cell as *const next_236_SyncCell<i32> as *mut next_236_SyncCell<i32>)).0
}

pub unsafe fn Fading_Table_Name_237(
    mut base: *const c_char,
    mut theater: TheaterType,
) -> *const c_char {
    let mut suffix: *const c_char = c"TEM".as_ptr();
    'switch: {
        match { (theater as i32) } {
            __v if __v == (TheaterType_THEATER_DESERT as i32) => {
                suffix = c"DES".as_ptr();
                break 'switch;
            }
            __v if __v == (TheaterType_THEATER_JUNGLE as i32) => {
                suffix = c"JUN".as_ptr();
                break 'switch;
            }
            __v if __v == (TheaterType_THEATER_TEMPERATE as i32) => {
                suffix = c"TEM".as_ptr();
                break 'switch;
            }
            __v if __v == (TheaterType_THEATER_WINTER as i32) => {
                suffix = c"WIN".as_ptr();
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
    (unsafe {
        cnc_snprintf(
            (*buf_238_get_mut()).as_mut_ptr()
                as *mut c_char,
            ::std::mem::size_of::<[c_char; 256]>() as usize,
            c"%s%s".as_ptr() as *const c_char,
            (base),
            (suffix),
        )
    });
    return ((*buf_238_get_mut()).as_mut_ptr()).cast_const();
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct buf_238_SyncCell<T>(T);
impl<T> std::ops::Deref for buf_238_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for buf_238_SyncCell<T> {}
unsafe impl<T> Send for buf_238_SyncCell<T> {}

unsafe fn __static_init_buf_238() -> buf_238_SyncCell<[c_char; 256]> {
    buf_238_SyncCell(unsafe {  [(0 as c_char); 256] 
    })
}

/// The static, initialised exactly once.
pub static buf_238: std::sync::OnceLock<buf_238_SyncCell<[c_char; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn buf_238_get() -> &'static [c_char; 256] {
    &buf_238.get_or_init(|| unsafe { __static_init_buf_238() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn buf_238_get_mut() -> &'static mut [c_char; 256] {
    let cell = buf_238.get_or_init(|| unsafe { __static_init_buf_238() });
    &mut (*(cell as *const buf_238_SyncCell<[c_char; 256]> as *mut buf_238_SyncCell<[c_char; 256]>)).0
}
pub unsafe fn Theater_From_Name_239(mut name: *const c_char) -> TheaterType {
    if (!(name).is_null())
        && (!(cnc_strstr(name, c"DESERT".as_ptr()) as *const c_char).is_null())
    {
        return (TheaterType_THEATER_DESERT);
    }
    if (!(name).is_null())
        && (!(cnc_strstr(name, c"JUNGLE".as_ptr()) as *const c_char).is_null())
    {
        return (TheaterType_THEATER_JUNGLE);
    }
    if (!(name).is_null())
        && (!(cnc_strstr(name, c"WINTER".as_ptr()) as *const c_char).is_null())
    {
        return (TheaterType_THEATER_WINTER);
    }
    if (!(name).is_null())
        && (!(cnc_strstr(name, c"SNOW".as_ptr()) as *const c_char).is_null())
    {
        return (TheaterType_THEATER_WINTER);
    }
    return (TheaterType_THEATER_TEMPERATE);
}
pub unsafe fn XYPixel_Coord_240(mut x: i32, mut y: i32) -> u32 {
    return ((((y) << (16)) | ((x) & (65535))) as u32);
}
pub unsafe fn Coord_Scatter_241(mut coord: u32, mut radius: i32, mut use_max: bool) -> u32 {
    return (coord);
}
pub unsafe fn WWGetPrivateProfileInt_242(
    mut section: *const c_char,
    mut entry: *const c_char,
    mut def: i32,
    mut file: *const c_char,
) -> i32 {
    return (def);
}
pub unsafe fn WWGetPrivateProfileString_243(
    mut section: *const c_char,
    mut entry: *const c_char,
    mut def: *const c_char,
    mut buffer: *mut c_char,
    mut size: u32,
    mut file: *const c_char,
) -> u32 {
    if (!(!(buffer).is_null())) || ((size) == (0_u32)) {
        return ((0) as u32);
    }
    let mut src: *const c_char = if !(def).is_null() { def } else { c"".as_ptr() };
    let mut n: u32 = ((cnc_strlen(src)) as u32);
    if ((n) >= (size)) {
        n = (size).wrapping_sub(1_u32);
    }
    {
        let mut __tmp_16 = { (buffer as *mut c_void) };
        let mut __tmp_17 = { (src as *const c_void) };
        let mut __tmp_18 = { (n as usize) };
        if __tmp_18 != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_17, __tmp_16, __tmp_18)
        }
        __tmp_16
    };
    (*buffer.offset((n) as isize)) = (0 as c_char);
    return (n);
}
pub unsafe fn WWWritePrivateProfileInt_244(
    mut section: *const c_char,
    mut entry: *const c_char,
    mut value: i32,
    mut file: *const c_char,
) -> i32 {
    return (1);
}
pub unsafe fn WWWritePrivateProfileString_245(
    mut section: *const c_char,
    mut entry: *const c_char,
    mut value: *const c_char,
    mut file: *const c_char,
) -> i32 {
    return (1);
}

pub unsafe fn Bound_246(mut value: i32, mut low: i32, mut high: i32) -> i32 {
    if ((value) < (low)) {
        return low;
    }
    if ((value) > (high)) {
        return high;
    }
    return value;
}
impl DynamicVectorClass_TriggerClass_ptr_ {
    pub unsafe fn operator_index_13(this: *mut Self, mut index: i32) -> *mut *mut TriggerClass {
        return &mut (*(*this).Data.offset((index) as isize));
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_const_ObjectTypeClass_ptr_ {
    pub Data: *mut *const ObjectTypeClass,
    pub ActiveCount: i32,
    pub Capacity_: i32,
    pub GrowthStep: i32,
}
impl DynamicVectorClass_const_ObjectTypeClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Add(this: *mut Self, mut object: *const *const ObjectTypeClass) -> i32 {
        if (((*this).ActiveCount) >= ((*this).Capacity_)) {
            let mut nc: i32 = if (((*this).Capacity_) > (0)) {
                (((*this).Capacity_) * (2))
            } else {
                (*this).GrowthStep
            };
            if ((nc) < (1)) {
                nc = 1;
            }
            let mut nd: *mut *const ObjectTypeClass = ((malloc_unsafe(
                (::std::mem::size_of::<*const ObjectTypeClass>() as usize)
                    .wrapping_mul((nc as usize)),
            ))
                as *mut *const ObjectTypeClass);
            {
                let mut i: i32 = 0;
                'loop_: while ((i) < ((*this).ActiveCount)) {
                    'for_body: {
                        (*nd.offset((i) as isize)) = (*(*this).Data.offset((i) as isize));
                    }
                    i.postfix_inc();
                }
            }
            {
                let mut i: i32 = (*this).ActiveCount;
                'loop_: while ((i) < (nc)) {
                    'for_body: {
                        (Box::leak(Box::new(std::ptr::null())) as *mut *const ObjectTypeClass);
                    }
                    i.postfix_inc();
                }
            }
            free_unsafe(((*this).Data as *mut c_void));
            (*this).Data = nd;
            (*this).Capacity_ = nc;
        }
        (*(*this).Data.offset(((*this).ActiveCount) as isize)) = (*object);
        return (*this).ActiveCount.postfix_inc();
    }
    pub unsafe fn operator_index_14(
        this: *const Self,
        mut index: i32,
    ) -> *const *const ObjectTypeClass {
        return &(*(*this).Data.offset((index) as isize));
    }
}
impl Default for DynamicVectorClass_const_ObjectTypeClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_const_ObjectTypeClass_ptr_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}

impl TypedPtrList_InfantryClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut InfantryClass {
        return (*this).Items[(index) as usize];
    }
}
impl TypedPtrList_UnitClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut UnitClass {
        return (*this).Items[(index) as usize];
    }
}
impl TypedPtrList_BuildingClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut BuildingClass {
        return (*this).Items[(index) as usize];
    }
}
impl TypedPtrList_AircraftClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut AircraftClass {
        return (*this).Items[(index) as usize];
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Layer_117_SyncCell<T>(T);
impl<T> std::ops::Deref for Layer_117_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Layer_117_SyncCell<T> {}
unsafe impl<T> Send for Layer_117_SyncCell<T> {}

unsafe fn __static_init_Layer_117() -> Layer_117_SyncCell<[LayerClass; 3]> {
    Layer_117_SyncCell(unsafe { 
        std::array::from_fn::<_, 3, _>(|_| {
            let mut __v: LayerClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static Layer_117: std::sync::OnceLock<Layer_117_SyncCell<[LayerClass; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Layer_117_get() -> &'static [LayerClass; 3] {
    &Layer_117.get_or_init(|| unsafe { __static_init_Layer_117() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Layer_117_get_mut() -> &'static mut [LayerClass; 3] {
    let cell = Layer_117.get_or_init(|| unsafe { __static_init_Layer_117() });
    &mut (*(cell as *const Layer_117_SyncCell<[LayerClass; 3]> as *mut Layer_117_SyncCell<[LayerClass; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FadingBrighten_118_SyncCell<T>(T);
impl<T> std::ops::Deref for FadingBrighten_118_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FadingBrighten_118_SyncCell<T> {}
unsafe impl<T> Send for FadingBrighten_118_SyncCell<T> {}

unsafe fn __static_init_FadingBrighten_118() -> FadingBrighten_118_SyncCell<[u8; 256]> {
    FadingBrighten_118_SyncCell(unsafe {  [0_u8; 256] 
    })
}

/// The static, initialised exactly once.
pub static FadingBrighten_118: std::sync::OnceLock<FadingBrighten_118_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FadingBrighten_118_get() -> &'static [u8; 256] {
    &FadingBrighten_118.get_or_init(|| unsafe { __static_init_FadingBrighten_118() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FadingBrighten_118_get_mut() -> &'static mut [u8; 256] {
    let cell = FadingBrighten_118.get_or_init(|| unsafe { __static_init_FadingBrighten_118() });
    &mut (*(cell as *const FadingBrighten_118_SyncCell<[u8; 256]> as *mut FadingBrighten_118_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FadingShade_119_SyncCell<T>(T);
impl<T> std::ops::Deref for FadingShade_119_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FadingShade_119_SyncCell<T> {}
unsafe impl<T> Send for FadingShade_119_SyncCell<T> {}

unsafe fn __static_init_FadingShade_119() -> FadingShade_119_SyncCell<[u8; 256]> {
    FadingShade_119_SyncCell(unsafe {  [0_u8; 256] 
    })
}

/// The static, initialised exactly once.
pub static FadingShade_119: std::sync::OnceLock<FadingShade_119_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FadingShade_119_get() -> &'static [u8; 256] {
    &FadingShade_119.get_or_init(|| unsafe { __static_init_FadingShade_119() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FadingShade_119_get_mut() -> &'static mut [u8; 256] {
    let cell = FadingShade_119.get_or_init(|| unsafe { __static_init_FadingShade_119() });
    &mut (*(cell as *const FadingShade_119_SyncCell<[u8; 256]> as *mut FadingShade_119_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FadingLight_120_SyncCell<T>(T);
impl<T> std::ops::Deref for FadingLight_120_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FadingLight_120_SyncCell<T> {}
unsafe impl<T> Send for FadingLight_120_SyncCell<T> {}

unsafe fn __static_init_FadingLight_120() -> FadingLight_120_SyncCell<[u8; 256]> {
    FadingLight_120_SyncCell(unsafe {  [0_u8; 256] 
    })
}

/// The static, initialised exactly once.
pub static FadingLight_120: std::sync::OnceLock<FadingLight_120_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FadingLight_120_get() -> &'static [u8; 256] {
    &FadingLight_120.get_or_init(|| unsafe { __static_init_FadingLight_120() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FadingLight_120_get_mut() -> &'static mut [u8; 256] {
    let cell = FadingLight_120.get_or_init(|| unsafe { __static_init_FadingLight_120() });
    &mut (*(cell as *const FadingLight_120_SyncCell<[u8; 256]> as *mut FadingLight_120_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RemapTables_121_SyncCell<T>(T);
impl<T> std::ops::Deref for RemapTables_121_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RemapTables_121_SyncCell<T> {}
unsafe impl<T> Send for RemapTables_121_SyncCell<T> {}

unsafe fn __static_init_RemapTables_121() -> RemapTables_121_SyncCell<[[[u8; 256]; 3]; 10]> {
    RemapTables_121_SyncCell(unsafe {  [[[0_u8; 256]; 3]; 10] 
    })
}

/// The static, initialised exactly once.
pub static RemapTables_121: std::sync::OnceLock<RemapTables_121_SyncCell<[[[u8; 256]; 3]; 10]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RemapTables_121_get() -> &'static [[[u8; 256]; 3]; 10] {
    &RemapTables_121.get_or_init(|| unsafe { __static_init_RemapTables_121() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RemapTables_121_get_mut() -> &'static mut [[[u8; 256]; 3]; 10] {
    let cell = RemapTables_121.get_or_init(|| unsafe { __static_init_RemapTables_121() });
    &mut (*(cell as *const RemapTables_121_SyncCell<[[[u8; 256]; 3]; 10]> as *mut RemapTables_121_SyncCell<[[[u8; 256]; 3]; 10]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FadingGreen_122_SyncCell<T>(T);
impl<T> std::ops::Deref for FadingGreen_122_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FadingGreen_122_SyncCell<T> {}
unsafe impl<T> Send for FadingGreen_122_SyncCell<T> {}

unsafe fn __static_init_FadingGreen_122() -> FadingGreen_122_SyncCell<[u8; 256]> {
    FadingGreen_122_SyncCell(unsafe {  [0_u8; 256] 
    })
}

/// The static, initialised exactly once.
pub static FadingGreen_122: std::sync::OnceLock<FadingGreen_122_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FadingGreen_122_get() -> &'static [u8; 256] {
    &FadingGreen_122.get_or_init(|| unsafe { __static_init_FadingGreen_122() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FadingGreen_122_get_mut() -> &'static mut [u8; 256] {
    let cell = FadingGreen_122.get_or_init(|| unsafe { __static_init_FadingGreen_122() });
    &mut (*(cell as *const FadingGreen_122_SyncCell<[u8; 256]> as *mut FadingGreen_122_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FadingYellow_123_SyncCell<T>(T);
impl<T> std::ops::Deref for FadingYellow_123_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FadingYellow_123_SyncCell<T> {}
unsafe impl<T> Send for FadingYellow_123_SyncCell<T> {}

unsafe fn __static_init_FadingYellow_123() -> FadingYellow_123_SyncCell<[u8; 256]> {
    FadingYellow_123_SyncCell(unsafe {  [0_u8; 256] 
    })
}

/// The static, initialised exactly once.
pub static FadingYellow_123: std::sync::OnceLock<FadingYellow_123_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FadingYellow_123_get() -> &'static [u8; 256] {
    &FadingYellow_123.get_or_init(|| unsafe { __static_init_FadingYellow_123() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FadingYellow_123_get_mut() -> &'static mut [u8; 256] {
    let cell = FadingYellow_123.get_or_init(|| unsafe { __static_init_FadingYellow_123() });
    &mut (*(cell as *const FadingYellow_123_SyncCell<[u8; 256]> as *mut FadingYellow_123_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FadingRed_124_SyncCell<T>(T);
impl<T> std::ops::Deref for FadingRed_124_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FadingRed_124_SyncCell<T> {}
unsafe impl<T> Send for FadingRed_124_SyncCell<T> {}

unsafe fn __static_init_FadingRed_124() -> FadingRed_124_SyncCell<[u8; 256]> {
    FadingRed_124_SyncCell(unsafe {  [0_u8; 256] 
    })
}

/// The static, initialised exactly once.
pub static FadingRed_124: std::sync::OnceLock<FadingRed_124_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FadingRed_124_get() -> &'static [u8; 256] {
    &FadingRed_124.get_or_init(|| unsafe { __static_init_FadingRed_124() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FadingRed_124_get_mut() -> &'static mut [u8; 256] {
    let cell = FadingRed_124.get_or_init(|| unsafe { __static_init_FadingRed_124() });
    &mut (*(cell as *const FadingRed_124_SyncCell<[u8; 256]> as *mut FadingRed_124_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TranslucentTable_125_SyncCell<T>(T);
impl<T> std::ops::Deref for TranslucentTable_125_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TranslucentTable_125_SyncCell<T> {}
unsafe impl<T> Send for TranslucentTable_125_SyncCell<T> {}

unsafe fn __static_init_TranslucentTable_125() -> TranslucentTable_125_SyncCell<[u8; 3584]> {
    TranslucentTable_125_SyncCell(unsafe {  [0_u8; 3584] 
    })
}

/// The static, initialised exactly once.
pub static TranslucentTable_125: std::sync::OnceLock<TranslucentTable_125_SyncCell<[u8; 3584]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TranslucentTable_125_get() -> &'static [u8; 3584] {
    &TranslucentTable_125.get_or_init(|| unsafe { __static_init_TranslucentTable_125() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TranslucentTable_125_get_mut() -> &'static mut [u8; 3584] {
    let cell = TranslucentTable_125.get_or_init(|| unsafe { __static_init_TranslucentTable_125() });
    &mut (*(cell as *const TranslucentTable_125_SyncCell<[u8; 3584]> as *mut TranslucentTable_125_SyncCell<[u8; 3584]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WhiteTranslucentTable_126_SyncCell<T>(T);
impl<T> std::ops::Deref for WhiteTranslucentTable_126_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WhiteTranslucentTable_126_SyncCell<T> {}
unsafe impl<T> Send for WhiteTranslucentTable_126_SyncCell<T> {}

unsafe fn __static_init_WhiteTranslucentTable_126() -> WhiteTranslucentTable_126_SyncCell<[u8; 512]> {
    WhiteTranslucentTable_126_SyncCell(unsafe {  [0_u8; 512] 
    })
}

/// The static, initialised exactly once.
pub static WhiteTranslucentTable_126: std::sync::OnceLock<WhiteTranslucentTable_126_SyncCell<[u8; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WhiteTranslucentTable_126_get() -> &'static [u8; 512] {
    &WhiteTranslucentTable_126.get_or_init(|| unsafe { __static_init_WhiteTranslucentTable_126() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WhiteTranslucentTable_126_get_mut() -> &'static mut [u8; 512] {
    let cell = WhiteTranslucentTable_126.get_or_init(|| unsafe { __static_init_WhiteTranslucentTable_126() });
    &mut (*(cell as *const WhiteTranslucentTable_126_SyncCell<[u8; 512]> as *mut WhiteTranslucentTable_126_SyncCell<[u8; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MouseTranslucentTable_127_SyncCell<T>(T);
impl<T> std::ops::Deref for MouseTranslucentTable_127_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MouseTranslucentTable_127_SyncCell<T> {}
unsafe impl<T> Send for MouseTranslucentTable_127_SyncCell<T> {}

unsafe fn __static_init_MouseTranslucentTable_127() -> MouseTranslucentTable_127_SyncCell<[u8; 1280]> {
    MouseTranslucentTable_127_SyncCell(unsafe {  [0_u8; 1280] 
    })
}

/// The static, initialised exactly once.
pub static MouseTranslucentTable_127: std::sync::OnceLock<MouseTranslucentTable_127_SyncCell<[u8; 1280]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MouseTranslucentTable_127_get() -> &'static [u8; 1280] {
    &MouseTranslucentTable_127.get_or_init(|| unsafe { __static_init_MouseTranslucentTable_127() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MouseTranslucentTable_127_get_mut() -> &'static mut [u8; 1280] {
    let cell = MouseTranslucentTable_127.get_or_init(|| unsafe { __static_init_MouseTranslucentTable_127() });
    &mut (*(cell as *const MouseTranslucentTable_127_SyncCell<[u8; 1280]> as *mut MouseTranslucentTable_127_SyncCell<[u8; 1280]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TransIconset_128_SyncCell<T>(T);
impl<T> std::ops::Deref for TransIconset_128_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TransIconset_128_SyncCell<T> {}
unsafe impl<T> Send for TransIconset_128_SyncCell<T> {}

unsafe fn __static_init_TransIconset_128() -> TransIconset_128_SyncCell<*const c_void> {
    TransIconset_128_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static TransIconset_128: std::sync::OnceLock<TransIconset_128_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TransIconset_128_get() -> &'static *const c_void {
    &TransIconset_128.get_or_init(|| unsafe { __static_init_TransIconset_128() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TransIconset_128_get_mut() -> &'static mut *const c_void {
    let cell = TransIconset_128.get_or_init(|| unsafe { __static_init_TransIconset_128() });
    &mut (*(cell as *const TransIconset_128_SyncCell<*const c_void> as *mut TransIconset_128_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitShadow_129_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitShadow_129_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitShadow_129_SyncCell<T> {}
unsafe impl<T> Send for UnitShadow_129_SyncCell<T> {}

unsafe fn __static_init_UnitShadow_129() -> UnitShadow_129_SyncCell<[u8; 512]> {
    UnitShadow_129_SyncCell(unsafe {  [0_u8; 512] 
    })
}

/// The static, initialised exactly once.
pub static UnitShadow_129: std::sync::OnceLock<UnitShadow_129_SyncCell<[u8; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitShadow_129_get() -> &'static [u8; 512] {
    &UnitShadow_129.get_or_init(|| unsafe { __static_init_UnitShadow_129() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitShadow_129_get_mut() -> &'static mut [u8; 512] {
    let cell = UnitShadow_129.get_or_init(|| unsafe { __static_init_UnitShadow_129() });
    &mut (*(cell as *const UnitShadow_129_SyncCell<[u8; 512]> as *mut UnitShadow_129_SyncCell<[u8; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpecialGhost_130_SyncCell<T>(T);
impl<T> std::ops::Deref for SpecialGhost_130_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpecialGhost_130_SyncCell<T> {}
unsafe impl<T> Send for SpecialGhost_130_SyncCell<T> {}

unsafe fn __static_init_SpecialGhost_130() -> SpecialGhost_130_SyncCell<[u8; 512]> {
    SpecialGhost_130_SyncCell(unsafe {  [0_u8; 512] 
    })
}

/// The static, initialised exactly once.
pub static SpecialGhost_130: std::sync::OnceLock<SpecialGhost_130_SyncCell<[u8; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpecialGhost_130_get() -> &'static [u8; 512] {
    &SpecialGhost_130.get_or_init(|| unsafe { __static_init_SpecialGhost_130() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpecialGhost_130_get_mut() -> &'static mut [u8; 512] {
    let cell = SpecialGhost_130.get_or_init(|| unsafe { __static_init_SpecialGhost_130() });
    &mut (*(cell as *const SpecialGhost_130_SyncCell<[u8; 512]> as *mut SpecialGhost_130_SyncCell<[u8; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShadowShapes_132_SyncCell<T>(T);
impl<T> std::ops::Deref for ShadowShapes_132_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShadowShapes_132_SyncCell<T> {}
unsafe impl<T> Send for ShadowShapes_132_SyncCell<T> {}

unsafe fn __static_init_ShadowShapes_132() -> ShadowShapes_132_SyncCell<*const c_void> {
    ShadowShapes_132_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static ShadowShapes_132: std::sync::OnceLock<ShadowShapes_132_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShadowShapes_132_get() -> &'static *const c_void {
    &ShadowShapes_132.get_or_init(|| unsafe { __static_init_ShadowShapes_132() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShadowShapes_132_get_mut() -> &'static mut *const c_void {
    let cell = ShadowShapes_132.get_or_init(|| unsafe { __static_init_ShadowShapes_132() });
    &mut (*(cell as *const ShadowShapes_132_SyncCell<*const c_void> as *mut ShadowShapes_132_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShadowTrans_133_SyncCell<T>(T);
impl<T> std::ops::Deref for ShadowTrans_133_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShadowTrans_133_SyncCell<T> {}
unsafe impl<T> Send for ShadowTrans_133_SyncCell<T> {}

unsafe fn __static_init_ShadowTrans_133() -> ShadowTrans_133_SyncCell<[u8; 1280]> {
    ShadowTrans_133_SyncCell(unsafe {  [0_u8; 1280] 
    })
}

/// The static, initialised exactly once.
pub static ShadowTrans_133: std::sync::OnceLock<ShadowTrans_133_SyncCell<[u8; 1280]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShadowTrans_133_get() -> &'static [u8; 1280] {
    &ShadowTrans_133.get_or_init(|| unsafe { __static_init_ShadowTrans_133() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShadowTrans_133_get_mut() -> &'static mut [u8; 1280] {
    let cell = ShadowTrans_133.get_or_init(|| unsafe { __static_init_ShadowTrans_133() });
    &mut (*(cell as *const ShadowTrans_133_SyncCell<[u8; 1280]> as *mut ShadowTrans_133_SyncCell<[u8; 1280]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CellRedraw_134_SyncCell<T>(T);
impl<T> std::ops::Deref for CellRedraw_134_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CellRedraw_134_SyncCell<T> {}
unsafe impl<T> Send for CellRedraw_134_SyncCell<T> {}

unsafe fn __static_init_CellRedraw_134() -> CellRedraw_134_SyncCell<BooleanVectorClass> {
    CellRedraw_134_SyncCell(unsafe { 
        {
            let mut __v: BooleanVectorClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static CellRedraw_134: std::sync::OnceLock<CellRedraw_134_SyncCell<BooleanVectorClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CellRedraw_134_get() -> &'static BooleanVectorClass {
    &CellRedraw_134.get_or_init(|| unsafe { __static_init_CellRedraw_134() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CellRedraw_134_get_mut() -> &'static mut BooleanVectorClass {
    let cell = CellRedraw_134.get_or_init(|| unsafe { __static_init_CellRedraw_134() });
    &mut (*(cell as *const CellRedraw_134_SyncCell<BooleanVectorClass> as *mut CellRedraw_134_SyncCell<BooleanVectorClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TacButton_131_SyncCell<T>(T);
impl<T> std::ops::Deref for TacButton_131_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TacButton_131_SyncCell<T> {}
unsafe impl<T> Send for TacButton_131_SyncCell<T> {}

unsafe fn __static_init_TacButton_131() -> TacButton_131_SyncCell<DisplayClass_TacticalClass> {
    TacButton_131_SyncCell(unsafe { 
        {
            let mut __v: DisplayClass_TacticalClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static TacButton_131: std::sync::OnceLock<TacButton_131_SyncCell<DisplayClass_TacticalClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TacButton_131_get() -> &'static DisplayClass_TacticalClass {
    &TacButton_131.get_or_init(|| unsafe { __static_init_TacButton_131() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TacButton_131_get_mut() -> &'static mut DisplayClass_TacticalClass {
    let cell = TacButton_131.get_or_init(|| unsafe { __static_init_TacButton_131() });
    &mut (*(cell as *const TacButton_131_SyncCell<DisplayClass_TacticalClass> as *mut TacButton_131_SyncCell<DisplayClass_TacticalClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IgnoreViewConstraints_135_SyncCell<T>(T);
impl<T> std::ops::Deref for IgnoreViewConstraints_135_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IgnoreViewConstraints_135_SyncCell<T> {}
unsafe impl<T> Send for IgnoreViewConstraints_135_SyncCell<T> {}

unsafe fn __static_init_IgnoreViewConstraints_135() -> IgnoreViewConstraints_135_SyncCell<bool> {
    IgnoreViewConstraints_135_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static IgnoreViewConstraints_135: std::sync::OnceLock<IgnoreViewConstraints_135_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IgnoreViewConstraints_135_get() -> &'static bool {
    &IgnoreViewConstraints_135.get_or_init(|| unsafe { __static_init_IgnoreViewConstraints_135() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IgnoreViewConstraints_135_get_mut() -> &'static mut bool {
    let cell = IgnoreViewConstraints_135.get_or_init(|| unsafe { __static_init_IgnoreViewConstraints_135() });
    &mut (*(cell as *const IgnoreViewConstraints_135_SyncCell<bool> as *mut IgnoreViewConstraints_135_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TEX_X_247_SyncCell<T>(T);
impl<T> std::ops::Deref for TEX_X_247_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TEX_X_247_SyncCell<T> {}
unsafe impl<T> Send for TEX_X_247_SyncCell<T> {}

unsafe fn __static_init_TEX_X_247() -> TEX_X_247_SyncCell<i32> {
    TEX_X_247_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static TEX_X_247: std::sync::OnceLock<TEX_X_247_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TEX_X_247_get() -> &'static i32 {
    &TEX_X_247.get_or_init(|| unsafe { __static_init_TEX_X_247() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TEX_X_247_get_mut() -> &'static mut i32 {
    let cell = TEX_X_247.get_or_init(|| unsafe { __static_init_TEX_X_247() });
    &mut (*(cell as *const TEX_X_247_SyncCell<i32> as *mut TEX_X_247_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TEX_Y_248_SyncCell<T>(T);
impl<T> std::ops::Deref for TEX_Y_248_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TEX_Y_248_SyncCell<T> {}
unsafe impl<T> Send for TEX_Y_248_SyncCell<T> {}

unsafe fn __static_init_TEX_Y_248() -> TEX_Y_248_SyncCell<i32> {
    TEX_Y_248_SyncCell(unsafe {  6 
    })
}

/// The static, initialised exactly once.
pub static TEX_Y_248: std::sync::OnceLock<TEX_Y_248_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TEX_Y_248_get() -> &'static i32 {
    &TEX_Y_248.get_or_init(|| unsafe { __static_init_TEX_Y_248() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TEX_Y_248_get_mut() -> &'static mut i32 {
    let cell = TEX_Y_248.get_or_init(|| unsafe { __static_init_TEX_Y_248() });
    &mut (*(cell as *const TEX_Y_248_SyncCell<i32> as *mut TEX_Y_248_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TEX_W_249_SyncCell<T>(T);
impl<T> std::ops::Deref for TEX_W_249_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TEX_W_249_SyncCell<T> {}
unsafe impl<T> Send for TEX_W_249_SyncCell<T> {}

unsafe fn __static_init_TEX_W_249() -> TEX_W_249_SyncCell<i32> {
    TEX_W_249_SyncCell(unsafe {  14 
    })
}

/// The static, initialised exactly once.
pub static TEX_W_249: std::sync::OnceLock<TEX_W_249_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TEX_W_249_get() -> &'static i32 {
    &TEX_W_249.get_or_init(|| unsafe { __static_init_TEX_W_249() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TEX_W_249_get_mut() -> &'static mut i32 {
    let cell = TEX_W_249.get_or_init(|| unsafe { __static_init_TEX_W_249() });
    &mut (*(cell as *const TEX_W_249_SyncCell<i32> as *mut TEX_W_249_SyncCell<i32>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _list_253_SyncCell<T>(T);
impl<T> std::ops::Deref for _list_253_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _list_253_SyncCell<T> {}
unsafe impl<T> Send for _list_253_SyncCell<T> {}

unsafe fn __static_init__list_253() -> _list_253_SyncCell<[i16; 30]> {
    _list_253_SyncCell(unsafe {  [0_i16; 30] 
    })
}

/// The static, initialised exactly once.
pub static _list_253: std::sync::OnceLock<_list_253_SyncCell<[i16; 30]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _list_253_get() -> &'static [i16; 30] {
    &_list_253.get_or_init(|| unsafe { __static_init__list_253() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _list_253_get_mut() -> &'static mut [i16; 30] {
    let cell = _list_253.get_or_init(|| unsafe { __static_init__list_253() });
    &mut (*(cell as *const _list_253_SyncCell<[i16; 30]> as *mut _list_253_SyncCell<[i16; 30]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _list_254_SyncCell<T>(T);
impl<T> std::ops::Deref for _list_254_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _list_254_SyncCell<T> {}
unsafe impl<T> Send for _list_254_SyncCell<T> {}

unsafe fn __static_init__list_254() -> _list_254_SyncCell<[i16; 50]> {
    _list_254_SyncCell(unsafe {  [0_i16; 50] 
    })
}

/// The static, initialised exactly once.
pub static _list_254: std::sync::OnceLock<_list_254_SyncCell<[i16; 50]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _list_254_get() -> &'static [i16; 50] {
    &_list_254.get_or_init(|| unsafe { __static_init__list_254() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _list_254_get_mut() -> &'static mut [i16; 50] {
    let cell = _list_254.get_or_init(|| unsafe { __static_init__list_254() });
    &mut (*(cell as *const _list_254_SyncCell<[i16; 50]> as *mut _list_254_SyncCell<[i16; 50]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CardShadow_256_SyncCell<T>(T);
impl<T> std::ops::Deref for CardShadow_256_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CardShadow_256_SyncCell<T> {}
unsafe impl<T> Send for CardShadow_256_SyncCell<T> {}

unsafe fn __static_init_CardShadow_256() -> CardShadow_256_SyncCell<[c_char; 16]> {
    CardShadow_256_SyncCell(unsafe { 
        [
            (-2_i32 as c_char),
            (0 as c_char),
            (1 as c_char),
            (2 as c_char),
            (3 as c_char),
            (-1_i32 as c_char),
            (4 as c_char),
            (-1_i32 as c_char),
            (5 as c_char),
            (6 as c_char),
            (-1_i32 as c_char),
            (-1_i32 as c_char),
            (7 as c_char),
            (-1_i32 as c_char),
            (-1_i32 as c_char),
            (-1_i32 as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static CardShadow_256: std::sync::OnceLock<CardShadow_256_SyncCell<[c_char; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CardShadow_256_get() -> &'static [c_char; 16] {
    &CardShadow_256.get_or_init(|| unsafe { __static_init_CardShadow_256() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CardShadow_256_get_mut() -> &'static mut [c_char; 16] {
    let cell = CardShadow_256.get_or_init(|| unsafe { __static_init_CardShadow_256() });
    &mut (*(cell as *const CardShadow_256_SyncCell<[c_char; 16]> as *mut CardShadow_256_SyncCell<[c_char; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DiagShadow_257_SyncCell<T>(T);
impl<T> std::ops::Deref for DiagShadow_257_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DiagShadow_257_SyncCell<T> {}
unsafe impl<T> Send for DiagShadow_257_SyncCell<T> {}

unsafe fn __static_init_DiagShadow_257() -> DiagShadow_257_SyncCell<[c_char; 16]> {
    DiagShadow_257_SyncCell(unsafe { 
        [
            (-2_i32 as c_char),
            (8 as c_char),
            (9 as c_char),
            (-1_i32 as c_char),
            (10 as c_char),
            (-1_i32 as c_char),
            (-1_i32 as c_char),
            (-1_i32 as c_char),
            (11 as c_char),
            (-1_i32 as c_char),
            (-1_i32 as c_char),
            (-1_i32 as c_char),
            (-1_i32 as c_char),
            (-1_i32 as c_char),
            (-1_i32 as c_char),
            (-1_i32 as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static DiagShadow_257: std::sync::OnceLock<DiagShadow_257_SyncCell<[c_char; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DiagShadow_257_get() -> &'static [c_char; 16] {
    &DiagShadow_257.get_or_init(|| unsafe { __static_init_DiagShadow_257() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DiagShadow_257_get_mut() -> &'static mut [c_char; 16] {
    let cell = DiagShadow_257.get_or_init(|| unsafe { __static_init_DiagShadow_257() });
    &mut (*(cell as *const DiagShadow_257_SyncCell<[c_char; 16]> as *mut DiagShadow_257_SyncCell<[c_char; 16]>)).0
}

pub unsafe fn should_exclude_from_selection_258(mut obj: *mut ObjectClass) -> bool {
    return (((unsafe { ObjectClass::What_Am_I(&raw const (*(obj).cast_const())) }) as i32)
        == (RTTIType_RTTI_UNIT as i32))
        && (((*(*(obj as *mut UnitClass)).Class).IsToHarvest)
            || (unsafe {
                UnitClass::operator_eq(&raw const (*(obj as *mut UnitClass)), UnitType_UNIT_MCV)
            }));
}

impl DisplayClass_TacticalClass {
pub unsafe fn Action(this: *mut Self, mut flags: u32, key: *mut KeyNumType) -> i32 {
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        let mut shadow: bool = false;
        let mut object: *mut ObjectClass = std::ptr::null_mut();
        let mut action: ActionType = ActionType_ACTION_NONE;
        let mut edge: bool = false;
        if (((flags)
            & (((((*LEFTPRESS_9_get_mut())
                | (*LEFTRELEASE_11_get_mut()))
                | (*RIGHTPRESS_13_get_mut()))
                | (*RIGHTRELEASE_15_get_mut()))
                as u32))
            != 0)
        {
            x = (*(*_Kbd_106_get_mut())).MouseQX;
            y = (*(*_Kbd_106_get_mut())).MouseQY;
        } else {
            x = (unsafe { Get_Mouse_X_175() });
            y = (unsafe { Get_Mouse_Y_176() });
            if (((x) == (0)) || ((y) == (199))) || ((x) == (319)) {
                edge = true;
            }
        }
        let mut coord: u32 = (unsafe {
            DisplayClass::Pixel_To_Coord(
                &raw mut (*Map_136_get_mut()),
                x,
                y,
            )
        });
        let mut cell: i16 = (unsafe { Coord_Cell_34(coord) });
        if (coord != 0) {
            shadow =
                ((!(unsafe {
                    CellClass::Is_Visible(
                        &raw const (*(unsafe {
                            MapClass::operator_index_26(
                                &raw mut (*(Map_136_get_mut() as *mut DisplayClass as *mut MapClass)),
                                cell,
                            )
                        })),
                        (*PlayerPtr_57_get_mut()),
                    )
                })) && (!(*Debug_Unshroud_85_get_mut())));
            x -= (*Map_136_get_mut()).TacPixelX;
            y -= (*Map_136_get_mut()).TacPixelY;
            if ((cell as i32)
                != ((*Map_136_get_mut()).ZoneCell as i32))
            {
                (unsafe {
                    DisplayClass::Set_Cursor_Pos(
                        &raw mut (*Map_136_get_mut()),
                        cell,
                    )
                });
            }
            if !(shadow) {
                object = (unsafe {
                    MapClass::Close_Object(
                        &raw const (*(Map_136_get_mut() as *mut DisplayClass as *const MapClass)),
                        coord,
                    )
                });
            }
            if ((unsafe {
                DynamicVectorArrayClass_ObjectClass_ptr__10__0_::Count_3(
                    &raw const (*CurrentObject_64_get_mut()),
                )
            }) != 0)
            {
                if !(object).is_null() {
                    action = (unsafe { Best_Object_Action_272(object) });
                } else {
                    action = (unsafe { Best_Object_Action_260(cell) });
                }
            } else {
                if (!(object).is_null())
                    && ((*(unsafe { ObjectClass::Class_Of(&raw const (*(object).cast_const())) }))
                        .IsSelectable)
                {
                    action = ActionType_ACTION_SELECT;
                }
                if ((*Map_136_get_mut()).IsRepairMode != 0) {
                    if ((!(object).is_null())
                        && (((unsafe { ObjectClass::Owner(&raw const (*(object).cast_const())) })
                            as i32)
                            == ((*(*(*PlayerPtr_57_get_mut()))
                                .Class)
                                .House as i32)))
                        && (unsafe { ObjectClass::Can_Repair(&raw const (*(object).cast_const())) })
                    {
                        action = ActionType_ACTION_REPAIR;
                    } else {
                        action = ActionType_ACTION_NO_REPAIR;
                    }
                }
                if ((*Map_136_get_mut()).IsSellMode != 0) {
                    if ((!(object).is_null())
                        && (((unsafe { ObjectClass::Owner(&raw const (*(object).cast_const())) })
                            as i32)
                            == ((*(*(*PlayerPtr_57_get_mut()))
                                .Class)
                                .House as i32)))
                        && (unsafe {
                            ObjectClass::Can_Demolish(&raw const (*(object).cast_const()))
                        })
                    {
                        if (((unsafe {
                            ObjectClass::What_Am_I(&raw const (*(object).cast_const()))
                        }) as i32)
                            == (RTTIType_RTTI_BUILDING as i32))
                        {
                            action = ActionType_ACTION_SELL;
                        } else {
                            action = ActionType_ACTION_SELL_UNIT;
                        }
                    } else {
                        if ((((*(unsafe {
                            MapClass::operator_index_26(
                                &raw mut (*(Map_136_get_mut() as *mut DisplayClass as *mut MapClass)),
                                cell,
                            )
                        }))
                        .Overlay as i32)
                            != (OverlayType_OVERLAY_NONE as i32))
                            && ((*(unsafe {
                                OverlayTypeClass::As_Reference(
                                    (*(unsafe {
                                        MapClass::operator_index_26(
                                            &raw mut (*(Map_136_get_mut() as *mut DisplayClass as *mut MapClass)),
                                            cell,
                                        )
                                    }))
                                    .Overlay,
                                )
                            }))
                            .IsWall))
                            && (((*(unsafe {
                                MapClass::operator_index_26(
                                    &raw mut (*(Map_136_get_mut() as *mut DisplayClass as *mut MapClass)),
                                    cell,
                                )
                            }))
                            .Owner as i32)
                                == ((*(*(*PlayerPtr_57_get_mut()))
                                .Class)
                                    .House as i32))
                        {
                            action = ActionType_ACTION_SELL;
                        } else {
                            action = ActionType_ACTION_NO_SELL;
                        }
                    }
                }
                if (((*Map_136_get_mut()).IsTargettingMode
                    as i32)
                    == (SpecialWeaponType_SPC_ION_CANNON as i32))
                {
                    action = ActionType_ACTION_ION;
                }
                if (((*Map_136_get_mut()).IsTargettingMode
                    as i32)
                    == (SpecialWeaponType_SPC_NUCLEAR_BOMB as i32))
                {
                    action = ActionType_ACTION_NUKE_BOMB;
                }
                if (((*Map_136_get_mut()).IsTargettingMode
                    as i32)
                    == (SpecialWeaponType_SPC_AIR_STRIKE as i32))
                {
                    action = ActionType_ACTION_AIR_STRIKE;
                }
                if !((*Map_136_get_mut()).PendingObject)
                    .is_null()
                {
                    action = ActionType_ACTION_NONE;
                }
            }
            if ((cell as i32)
                != ((*Map_136_get_mut()).ZoneCell as i32))
            {
                (unsafe {
                    DisplayClass::Set_Cursor_Pos(
                        &raw mut (*Map_136_get_mut()),
                        cell,
                    )
                });
            }
            if (((flags)
                & ((*RIGHTPRESS_13_get_mut()) as u32))
                != 0)
            {
                (unsafe {
                    DisplayClass::Mouse_Right_Press(
                        &raw mut (*Map_136_get_mut()),
                    )
                });
            }
            if (((flags) & ((*LEFTUP_12_get_mut()) as u32))
                != 0)
                && ((*Map_136_get_mut()).IsRubberBand != 0)
            {
                flags |= ((*LEFTRELEASE_11_get_mut()) as u32);
            }
            if !(edge) {
                if (((flags)
                    & ((*LEFTUP_12_get_mut()) as u32))
                    != 0)
                {
                    (unsafe {
                        DisplayClass::Mouse_Left_Up(
                            &raw mut (*Map_136_get_mut()),
                            shadow,
                            object,
                            action,
                            false,
                        )
                    });
                }
            }
            if (((flags)
                & ((*LEFTRELEASE_11_get_mut()) as u32))
                != 0)
            {
                (unsafe {
                    DisplayClass::Mouse_Left_Release(
                        &raw mut (*Map_136_get_mut()),
                        cell,
                        x,
                        y,
                        object,
                        action,
                        false,
                    )
                });
            }
            if (!(edge))
                && (((flags)
                    & ((*LEFTPRESS_9_get_mut()) as u32))
                    != 0)
            {
                (unsafe {
                    DisplayClass::Mouse_Left_Press(
                        &raw mut (*Map_136_get_mut()),
                        x,
                        y,
                    )
                });
            }
            if (((flags) & ((*LEFTHELD_10_get_mut()) as u32))
                != 0)
            {
                (unsafe {
                    DisplayClass::Mouse_Left_Held(
                        &raw mut (*Map_136_get_mut()),
                        x,
                        y,
                    )
                });
            }
        }
        return (unsafe { GadgetClass::Action(this as *mut GadgetClass, 0_u32, key) });
    }
pub unsafe fn Selection_At_Mouse(this: *mut Self, mut flags: u32, key: *mut KeyNumType) -> i32 {
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        let mut edge: bool = false;
        if (((flags)
            & (((((*LEFTPRESS_9_get_mut())
                | (*LEFTRELEASE_11_get_mut()))
                | (*RIGHTPRESS_13_get_mut()))
                | (*RIGHTRELEASE_15_get_mut()))
                as u32))
            != 0)
        {
            x = (*(*_Kbd_106_get_mut())).MouseQX;
            y = (*(*_Kbd_106_get_mut())).MouseQY;
        } else {
            x = (unsafe { Get_Mouse_X_175() });
            y = (unsafe { Get_Mouse_Y_176() });
            if (((x) == (0)) || ((y) == (199))) || ((x) == (319)) {
                edge = true;
            }
        }
        let mut coord: u32 = (unsafe {
            DisplayClass::Pixel_To_Coord(
                &raw mut (*Map_136_get_mut()),
                x,
                y,
            )
        });
        let mut cell: i16 = (unsafe { Coord_Cell_34(coord) });
        if (coord != 0) {
            let mut shadow: bool =
                ((!(unsafe {
                    CellClass::Is_Visible(
                        &raw const (*(unsafe {
                            MapClass::operator_index_26(
                                &raw mut (*(Map_136_get_mut() as *mut DisplayClass as *mut MapClass)),
                                cell,
                            )
                        })),
                        (*PlayerPtr_57_get_mut()),
                    )
                })) && (!(*Debug_Unshroud_85_get_mut())));
            x -= (*Map_136_get_mut()).TacPixelX;
            y -= (*Map_136_get_mut()).TacPixelY;
            if ((cell as i32)
                != ((*Map_136_get_mut()).ZoneCell as i32))
            {
                (unsafe {
                    DisplayClass::Set_Cursor_Pos(
                        &raw mut (*Map_136_get_mut()),
                        cell,
                    )
                });
            }
            let mut object: *mut ObjectClass = std::ptr::null_mut();
            if !(shadow) {
                object = (unsafe {
                    MapClass::Close_Object(
                        &raw const (*(Map_136_get_mut() as *mut DisplayClass as *const MapClass)),
                        coord,
                    )
                });
            }
            if !((object).is_null()) {
                let mut shiftdown: bool =
                    (unsafe { DLL_Export_Get_Input_Key_State_183(KeyNumType_KN_LSHIFT) });
                if shiftdown {
                    (unsafe {
                        DisplayClass::Mouse_Left_Release(
                            &raw mut (*Map_136_get_mut()),
                            cell,
                            x,
                            y,
                            object,
                            ActionType_ACTION_TOGGLE_SELECT,
                            false,
                        )
                    });
                } else {
                    (unsafe {
                        DisplayClass::Mouse_Left_Release(
                            &raw mut (*Map_136_get_mut()),
                            cell,
                            x,
                            y,
                            object,
                            ActionType_ACTION_SELECT,
                            false,
                        )
                    });
                }
            } else {
                (unsafe { Unselect_All_199() });
            }
        }
        return 0;
    }
pub unsafe fn Command_Object(this: *mut Self, mut flags: u32, key: *mut KeyNumType) -> i32 {
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        let mut edge: bool = false;
        if (((flags)
            & (((((*LEFTPRESS_9_get_mut())
                | (*LEFTRELEASE_11_get_mut()))
                | (*RIGHTPRESS_13_get_mut()))
                | (*RIGHTRELEASE_15_get_mut()))
                as u32))
            != 0)
        {
            x = (*(*_Kbd_106_get_mut())).MouseQX;
            y = (*(*_Kbd_106_get_mut())).MouseQY;
        } else {
            x = (unsafe { Get_Mouse_X_175() });
            y = (unsafe { Get_Mouse_Y_176() });
            if (((x) == (0)) || ((y) == (199))) || ((x) == (319)) {
                edge = true;
            }
        }
        let mut coord: u32 = (unsafe {
            DisplayClass::Pixel_To_Coord(
                &raw mut (*Map_136_get_mut()),
                x,
                y,
            )
        });
        let mut cell: i16 = (unsafe { Coord_Cell_34(coord) });
        let mut action: ActionType = ActionType_ACTION_NONE;
        if (coord != 0) {
            let mut shadow: bool =
                ((!(unsafe {
                    CellClass::Is_Visible(
                        &raw const (*(unsafe {
                            MapClass::operator_index_26(
                                &raw mut (*(Map_136_get_mut() as *mut DisplayClass as *mut MapClass)),
                                cell,
                            )
                        })),
                        (*PlayerPtr_57_get_mut()),
                    )
                })) && (!(*Debug_Unshroud_85_get_mut())));
            x -= (*Map_136_get_mut()).TacPixelX;
            y -= (*Map_136_get_mut()).TacPixelY;
            if ((cell as i32)
                != ((*Map_136_get_mut()).ZoneCell as i32))
            {
                (unsafe {
                    DisplayClass::Set_Cursor_Pos(
                        &raw mut (*Map_136_get_mut()),
                        cell,
                    )
                });
            }
            let mut object: *mut ObjectClass = std::ptr::null_mut();
            if !(shadow) {
                object = (unsafe {
                    MapClass::Close_Object(
                        &raw const (*(Map_136_get_mut() as *mut DisplayClass as *const MapClass)),
                        coord,
                    )
                });
            }
            if ((unsafe {
                DynamicVectorArrayClass_ObjectClass_ptr__10__0_::Count_3(
                    &raw const (*CurrentObject_64_get_mut()),
                )
            }) != 0)
            {
                if !(object).is_null() {
                    action = (unsafe { Best_Object_Action_272(object) });
                } else {
                    action = (unsafe { Best_Object_Action_260(cell) });
                }
            }
            if ((action as i32) != (ActionType_ACTION_SELECT as i32)) {
                (unsafe {
                    DisplayClass::Mouse_Left_Release(
                        &raw mut (*Map_136_get_mut()),
                        cell,
                        x,
                        y,
                        object,
                        action,
                        false,
                    )
                });
            }
        }
        return 0;
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _priority_actions_261_SyncCell<T>(T);
impl<T> std::ops::Deref for _priority_actions_261_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _priority_actions_261_SyncCell<T> {}
unsafe impl<T> Send for _priority_actions_261_SyncCell<T> {}

unsafe fn __static_init__priority_actions_261() -> _priority_actions_261_SyncCell<[ActionType; 6]> {
    _priority_actions_261_SyncCell(unsafe { 
        [
            ActionType_ACTION_ATTACK,
            ActionType_ACTION_ENTER,
            ActionType_ACTION_REPAIR,
            ActionType_ACTION_SABOTAGE,
            ActionType_ACTION_CAPTURE,
            ActionType_ACTION_MOVE,
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _priority_actions_261: std::sync::OnceLock<_priority_actions_261_SyncCell<[ActionType; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _priority_actions_261_get() -> &'static [ActionType; 6] {
    &_priority_actions_261.get_or_init(|| unsafe { __static_init__priority_actions_261() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _priority_actions_261_get_mut() -> &'static mut [ActionType; 6] {
    let cell = _priority_actions_261.get_or_init(|| unsafe { __static_init__priority_actions_261() });
    &mut (*(cell as *const _priority_actions_261_SyncCell<[ActionType; 6]> as *mut _priority_actions_261_SyncCell<[ActionType; 6]>)).0
}
pub unsafe fn get_action_priority_262(mut action: ActionType) -> i32 {
    {
        let mut i: i32 = 0;
        'loop_: while ((i as usize)
            < ((::std::mem::size_of::<[ActionType; 6]>() as usize)
                .wrapping_div((::std::mem::size_of::<ActionType>() as usize))))
        {
            'for_body: {
                if (((*_priority_actions_261_get_mut())
                    [(i) as usize] as i32)
                    == (action as i32))
                {
                    return i;
                }
            }
            i.prefix_inc();
        }
    }
    return 2147483647;
}
pub unsafe fn index_of_263(
    list: *const DynamicVectorClass_const_ObjectTypeClass_ptr_,
    mut object: *const ObjectTypeClass,
) -> i32 {
    {
        let mut i: i32 = 0;
        'loop_: while ((i)
            < (unsafe { DynamicVectorClass_const_ObjectTypeClass_ptr_::Count(&raw const (*list)) }))
        {
            'for_body: {
                if ((*(unsafe {
                    DynamicVectorClass_const_ObjectTypeClass_ptr_::operator_index_14(
                        &raw const (*list),
                        i,
                    )
                })) == (object))
                {
                    return i;
                }
            }
            i.postfix_inc();
        }
    }
    return -1_i32;
}
pub unsafe fn Best_Object_With_ActionT_264(
    objects: *mut DynamicVectorClass_ObjectClass_ptr_,
    mut subject: *mut ObjectClass,
) -> *mut ObjectClass {
    let mut checked_types: DynamicVectorClass_const_ObjectTypeClass_ptr_ = std::mem::zeroed();
    if ((unsafe { DynamicVectorClass_ObjectClass_ptr_::Count(&raw const (*objects)) }) != 0) {
        let mut best_priority: i32 = 2147483647;
        let mut best_object: *mut ObjectClass = (*(unsafe {
            DynamicVectorClass_ObjectClass_ptr_::operator_index_13(&raw mut (*objects), 0)
        }));
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe { DynamicVectorClass_ObjectClass_ptr_::Count(&raw const (*objects)) }))
            {
                'for_body: {
                    let mut object: *mut ObjectClass = (*(unsafe {
                        DynamicVectorClass_ObjectClass_ptr_::operator_index_13(
                            &raw mut (*objects),
                            i,
                        )
                    }));
                    let mut type_: *const ObjectTypeClass =
                        (unsafe { ObjectClass::Class_Of(&raw const (*(object).cast_const())) });
                    if ((unsafe { index_of_263(&checked_types, type_) }) != (-1_i32)) {
                        break 'for_body;
                    }
                    (unsafe {
                        DynamicVectorClass_const_ObjectTypeClass_ptr_::Add(
                            &raw mut checked_types,
                            &type_,
                        )
                    });
                    let mut action: ActionType = (unsafe {
                        ObjectClass::What_Action_24(
                            &raw const (*(object).cast_const()),
                            (subject).cast_const(),
                        )
                    });
                    let mut priority: i32 = (unsafe { get_action_priority_262(action) });
                    if ((priority) < (best_priority)) {
                        best_priority = priority;
                        best_object = object;
                        if ((best_priority) == (0)) {
                            break 'loop_;
                        }
                    }
                }
                i.prefix_inc();
            }
        }
        return best_object;
    }
    return std::ptr::null_mut();
}
pub unsafe fn Best_Object_With_ActionT_265(
    objects: *mut DynamicVectorClass_ObjectClass_ptr_,
    mut subject: i16,
) -> *mut ObjectClass {
    let mut checked_types: DynamicVectorClass_const_ObjectTypeClass_ptr_ = std::mem::zeroed();
    if ((unsafe { DynamicVectorClass_ObjectClass_ptr_::Count(&raw const (*objects)) }) != 0) {
        let mut best_priority: i32 = 2147483647;
        let mut best_object: *mut ObjectClass = (*(unsafe {
            DynamicVectorClass_ObjectClass_ptr_::operator_index_13(&raw mut (*objects), 0)
        }));
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe { DynamicVectorClass_ObjectClass_ptr_::Count(&raw const (*objects)) }))
            {
                'for_body: {
                    let mut object: *mut ObjectClass = (*(unsafe {
                        DynamicVectorClass_ObjectClass_ptr_::operator_index_13(
                            &raw mut (*objects),
                            i,
                        )
                    }));
                    let mut type_: *const ObjectTypeClass =
                        (unsafe { ObjectClass::Class_Of(&raw const (*(object).cast_const())) });
                    if ((unsafe { index_of_263(&checked_types, type_) }) != (-1_i32)) {
                        break 'for_body;
                    }
                    (unsafe {
                        DynamicVectorClass_const_ObjectTypeClass_ptr_::Add(
                            &raw mut checked_types,
                            &type_,
                        )
                    });
                    let mut action: ActionType = (unsafe {
                        ObjectClass::What_Action_25(&raw const (*(object).cast_const()), subject)
                    });
                    let mut priority: i32 = (unsafe { get_action_priority_262(action) });
                    if ((priority) < (best_priority)) {
                        best_priority = priority;
                        best_object = object;
                        if ((best_priority) == (0)) {
                            break 'loop_;
                        }
                    }
                }
                i.prefix_inc();
            }
        }
        return best_object;
    }
    return std::ptr::null_mut();
}
pub unsafe fn Best_Object_With_Action_266(
    objects: *mut DynamicVectorClass_ObjectClass_ptr_,
    mut object: *mut ObjectClass,
) -> *mut ObjectClass {
    return (unsafe { Best_Object_With_ActionT_264(objects, object) });
}
pub unsafe fn Best_Object_With_Action_267(
    objects: *mut DynamicVectorClass_ObjectClass_ptr_,
    mut cell: i16,
) -> *mut ObjectClass {
    return (unsafe { Best_Object_With_ActionT_265(objects, cell) });
}
pub unsafe fn Best_Object_Action_268(
    objects: *mut DynamicVectorClass_ObjectClass_ptr_,
    mut object: *mut ObjectClass,
) -> ActionType {
    let mut obj: *mut ObjectClass = (unsafe { Best_Object_With_Action_266(objects, object) });
    return if (!((obj).is_null())) {
        (unsafe {
            ObjectClass::What_Action_24(&raw const (*(obj).cast_const()), (object).cast_const())
        })
    } else {
        ActionType_ACTION_NONE
    };
}
pub unsafe fn Best_Object_Action_269(
    objects: *mut DynamicVectorClass_ObjectClass_ptr_,
    mut cell: i16,
) -> ActionType {
    let mut obj: *mut ObjectClass = (unsafe { Best_Object_With_Action_267(objects, cell) });
    return if (!((obj).is_null())) {
        (unsafe { ObjectClass::What_Action_25(&raw const (*(obj).cast_const()), cell) })
    } else {
        ActionType_ACTION_NONE
    };
}
pub unsafe fn Best_Object_With_Action_270(mut object: *mut ObjectClass) -> *mut ObjectClass {
    return (unsafe {
        Best_Object_With_Action_266(
            (unsafe {
                DynamicVectorArrayClass_ObjectClass_ptr__10__0_::Raw_15(
                    &raw mut (*CurrentObject_64_get_mut()),
                )
            }),
            object,
        )
    });
}
pub unsafe fn Best_Object_With_Action_271(mut cell: i16) -> *mut ObjectClass {
    return (unsafe {
        Best_Object_With_Action_267(
            (unsafe {
                DynamicVectorArrayClass_ObjectClass_ptr__10__0_::Raw_15(
                    &raw mut (*CurrentObject_64_get_mut()),
                )
            }),
            cell,
        )
    });
}
pub unsafe fn Best_Object_Action_272(mut object: *mut ObjectClass) -> ActionType {
    return (unsafe {
        Best_Object_Action_268(
            (unsafe {
                DynamicVectorArrayClass_ObjectClass_ptr__10__0_::Raw_15(
                    &raw mut (*CurrentObject_64_get_mut()),
                )
            }),
            object,
        )
    });
}
pub unsafe fn Best_Object_Action_260(mut cell: i16) -> ActionType {
    return (unsafe {
        Best_Object_Action_269(
            (unsafe {
                DynamicVectorArrayClass_ObjectClass_ptr__10__0_::Raw_15(
                    &raw mut (*CurrentObject_64_get_mut()),
                )
            }),
            cell,
        )
    });
}
pub unsafe fn __cpp2rust_init_globals() {
    *LEFTPRESS_9_get();
    *LEFTHELD_10_get();
    *LEFTRELEASE_11_get();
    *LEFTUP_12_get();
    *RIGHTPRESS_13_get();
    *RIGHTHELD_14_get();
    *RIGHTRELEASE_15_get();
    *RIGHTUP_16_get();
    *KEYBOARD_INPUT_17_get();
    *SHAPE_NORMAL_18_get();
    *SHAPE_WIN_REL_19_get();
    *SHAPE_CENTER_20_get();
    *SHAPE_FADING_21_get();
    *SHAPE_GHOST_22_get();
    *VOX_DEPLOY_23_get();
    *WAYPT_HOME_24_get();
    *WAYPT_REINF_25_get();
    *WAYPT_SPECIAL_26_get();
    *WAYPT_COUNT_27_get();
    *TARGET_NONE_55_get();
    *Stub_MouseX_99_get();
    *Stub_MouseY_100_get();
    *Stub_ShiftDown_101_get();
    *Stub_TargetLegalFlag_102_get();
    *Stub_AsObjectPtr_103_get();
    *Stub_TypeInitCount_104_get();
    *Stub_TypeInitLast_137_get();
    *Stub_HideMouseCount_138_get();
    *Stub_ShowMouseCount_139_get();
    *Stub_SpeakCount_140_get();
    *Stub_SpeakLast_141_get();
    *Stub_GlyphXCount_142_get();
    *Stub_GlyphXChecksum_143_get();
    *Stub_ChangeWindowCount_144_get();
    *Stub_ChangeWindowLast_145_get();
    *Stub_ResetTheaterCount_146_get();
    *Stub_PaletteBuildCount_147_get();
    *Stub_RetrieveCount_148_get();
    *Stub_LastRetrieveName_149_get();
    *Stub_LoadAllocCount_150_get();
    *Stub_FindOrMakeCount_151_get();
    *Stub_UnselectAllCount_152_get();
    *Stub_BenchCounts_153_get();
    *Stub_RandomIndex_154_get();
    *Stub_RandomValues_155_get();
    *Stub_RandomValueCount_156_get();
    *Stub_StringWidthPerChar_157_get();
    *Stub_StringWidthOverride_158_get();
    *Stub_DrawShapeCount_159_get();
    *Stub_DrawShapeLastNum_160_get();
    *Stub_DrawShapeLastX_161_get();
    *Stub_DrawShapeLastY_162_get();
    *Stub_DrawShapeLastWindow_163_get();
    *Stub_DrawShapeLastFlags_164_get();
    *TemplateStubTable_191_get();
    *OverlayStubTable_192_get();
    *SmudgeStubTable_193_get();
    *HouseTypeTable_56_get();
    *HouseTable_196_get();
    *HouseInitFlag_197_get();
    *PlayerPtr_57_get();
    *DummyType_198_get();
    *Infantry_58_get();
    *Units_59_get();
    *Buildings_60_get();
    *Vessels_61_get();
    *Aircraft_62_get();
    *Logic_63_get();
    *CurrentObject_64_get();
    *AllowVoice_65_get();
    *FormMove_66_get();
    *FormSpeed_67_get();
    *FormMaxSpeed_68_get();
    *TriggerPool_201_get();
    *TriggerPoolCount_202_get();
    *SeenBuff_69_get();
    *HidPage_70_get();
    *SeenPage_71_get();
    *LogicPageStorage_205_get();
    *LogicPage_72_get();
    *GamePalette_73_get();
    *OriginalPalette_74_get();
    *ColorRemaps_75_get();
    *Theaters_76_get();
    *TheaterBufferObj_213_get();
    *TheaterBuffer_77_get();
    *FastKey_78_get();
    *LastTheater_79_get();
    *TheaterData_81_get();
    *DummyIconset_214_get();
    *DummyIconsetInit_215_get();
    *INISection_218_get();
    *INIEntry_219_get();
    *INIValue_220_get();
    *INITrig_221_get();
    *INICount_222_get();
    *UUData_225_get();
    *UULen_226_get();
    *UUSection_227_get();
    *_staging_buffer_82_get();
    *Scen_83_get();
    *Debug_Map_84_get();
    *Debug_Unshroud_85_get();
    *PassedProximity_86_get();
    *ScenarioInit_87_get();
    *ShareAllyVisibility_88_get();
    *GlyphXClientSidebarWidthInLeptons_89_get();
    *WindowList_90_get();
    *Window_91_get();
    *Session_92_get();
    *Rule_93_get();
    *Options_94_get();
    *OutList_95_get();
    *ChronalVortex_96_get();
    *KeyboardObj_230_get();
    *Keyboard_97_get();
    *Buttons_98_get();
    *Map_136_get();
    *_Kbd_106_get();
    *Waypoint_107_get();
    *Views_108_get();
    *CellTriggers_109_get();
    *Messages_110_get();
    *GameToPlay_111_get();
    *FontHeight_112_get();
    *ShapeBufferSize_113_get();
    *CachedIconsDrawn_114_get();
    *UnCachedIconsDrawn_115_get();
    *OverlappedVideoBlits_116_get();
    *Layer_117_get();
    *FadingBrighten_118_get();
    *FadingShade_119_get();
    *FadingLight_120_get();
    *RemapTables_121_get();
    *FadingGreen_122_get();
    *FadingYellow_123_get();
    *FadingRed_124_get();
    *TranslucentTable_125_get();
    *WhiteTranslucentTable_126_get();
    *MouseTranslucentTable_127_get();
    *TransIconset_128_get();
    *UnitShadow_129_get();
    *SpecialGhost_130_get();
    *ShadowShapes_132_get();
    *ShadowTrans_133_get();
    *CellRedraw_134_get();
    *TacButton_131_get();
    *IgnoreViewConstraints_135_get();
    *TEX_X_247_get();
    *TEX_Y_248_get();
    *TEX_W_249_get();
    *_priority_actions_261_get();
}

impl Default for LogicClass {
    fn default() -> Self { unsafe { std::mem::zeroed() } }
}

static mut TheaterIcons_250: std::cell::LazyCell<*mut MixFileClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
