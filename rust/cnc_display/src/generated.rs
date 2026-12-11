use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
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
pub unsafe fn operator_inc_0(ht: *mut HousesType) -> HousesType {
    (*ht) = ((((*ht) as i32) + (1)) as HousesType);
    return (*ht);
}
pub unsafe fn operator_post_inc_1(ht: *mut HousesType, mut _a1: i32) -> HousesType {
    let mut o: HousesType = (*ht);
    (*ht) = ((((*ht) as i32) + (1)) as HousesType);
    return o;
}
pub type LayerType = c_char;
pub const LayerType_LAYER_NONE: LayerType = -1;
pub const LayerType_LAYER_SURFACE: LayerType = 0;
pub const LayerType_LAYER_GROUND: LayerType = 1;
pub const LayerType_LAYER_AIR: LayerType = 2;
pub const LayerType_LAYER_TOP: LayerType = 3;
pub const LayerType_LAYER_COUNT: LayerType = 4;
pub const LayerType_LAYER_FIRST: LayerType = 0;
pub unsafe fn operator_inc_2(mut n: *mut LayerType) -> LayerType {
    (*n) = ((((*n) as i32) + (1)) as LayerType);
    return (*n);
}
pub unsafe fn operator_post_inc_3(mut n: *mut LayerType, mut _a1: i32) -> LayerType {
    let mut o: LayerType = (*n);
    (unsafe {
        let _n: *mut LayerType = n;
        operator_inc_2(_n)
    });
    return o;
}
pub type SpecialWeaponType = c_char;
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
pub type TheaterType = c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 0;
pub const TheaterType_THEATER_SNOW: TheaterType = 1;
pub const TheaterType_THEATER_INTERIOR: TheaterType = 2;
pub const TheaterType_THEATER_COUNT: TheaterType = 3;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
pub unsafe fn operator_inc_4(mut n: *mut TheaterType) -> TheaterType {
    (*n) = ((((*n) as i32) + (1)) as TheaterType);
    return (*n);
}
pub unsafe fn operator_post_inc_5(mut n: *mut TheaterType, mut _a1: i32) -> TheaterType {
    let mut o: TheaterType = (*n);
    (unsafe {
        let _n: *mut TheaterType = n;
        operator_inc_4(_n)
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
pub const GameType_GAME_SKIRMISH: GameType = 5;
pub const GameType_GAME_TEN: GameType = 6;
pub const GameType_GAME_MPATH: GameType = 7;
pub const GameType_GAME_GLYPHX_MULTIPLAYER: GameType = 8;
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
pub const MouseType_MOUSE_NUCLEAR_BOMB: MouseType = 29;
pub const MouseType_MOUSE_AIR_STRIKE: MouseType = 30;
pub const MouseType_MOUSE_DEMOLITIONS: MouseType = 31;
pub const MouseType_MOUSE_AREA_GUARD: MouseType = 32;
pub const MouseType_MOUSE_HEAL: MouseType = 33;
pub const MouseType_MOUSE_DAMAGE: MouseType = 34;
pub const MouseType_MOUSE_GREPAIR: MouseType = 35;
pub const MouseType_MOUSE_STAY_ATTACK: MouseType = 36;
pub const MouseType_MOUSE_NO_DEPLOY: MouseType = 37;
pub const MouseType_MOUSE_NO_ENTER: MouseType = 38;
pub const MouseType_MOUSE_NO_GREPAIR: MouseType = 39;
pub const MouseType_MOUSE_CHRONO_SELECT: MouseType = 40;
pub const MouseType_MOUSE_CHRONO_DEST: MouseType = 41;
pub const MouseType_MOUSE_COUNT: MouseType = 42;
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
pub unsafe fn operator_inc_6(mut n: *mut FacingType) -> FacingType {
    (*n) = ((((*n) as i32) + (1)) as FacingType);
    return (*n);
}
pub unsafe fn operator_post_inc_7(mut n: *mut FacingType, mut _a1: i32) -> FacingType {
    let mut o: FacingType = (*n);
    (unsafe {
        let _n: *mut FacingType = n;
        operator_inc_6(_n)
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
pub type SourceType = c_char;
pub const SourceType_SOURCE_NONE: SourceType = -1;
pub const SourceType_SOURCE_NORTH: SourceType = 0;
pub const SourceType_SOURCE_EAST: SourceType = 1;
pub const SourceType_SOURCE_SOUTH: SourceType = 2;
pub const SourceType_SOURCE_WEST: SourceType = 3;
pub const SourceType_SOURCE_AIR: SourceType = 4;
pub const SourceType_SOURCE_COUNT: SourceType = 5;
pub const SourceType_SOURCE_FIRST: SourceType = 0;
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
struct LEFTPRESS_8_SyncCell<T>(T);
impl<T> std::ops::Deref for LEFTPRESS_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LEFTPRESS_8_SyncCell<T> {}
unsafe impl<T> Send for LEFTPRESS_8_SyncCell<T> {}

unsafe fn __static_init_LEFTPRESS_8() -> LEFTPRESS_8_SyncCell<i32> {
    LEFTPRESS_8_SyncCell(unsafe {  1 
    })
}

/// The static, initialised exactly once.
pub static LEFTPRESS_8: std::sync::OnceLock<LEFTPRESS_8_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LEFTPRESS_8_get() -> &'static i32 {
    &LEFTPRESS_8.get_or_init(|| unsafe { __static_init_LEFTPRESS_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LEFTPRESS_8_get_mut() -> &'static mut i32 {
    let cell = LEFTPRESS_8.get_or_init(|| unsafe { __static_init_LEFTPRESS_8() });
    &mut (*(cell as *const LEFTPRESS_8_SyncCell<i32> as *mut LEFTPRESS_8_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LEFTHELD_9_SyncCell<T>(T);
impl<T> std::ops::Deref for LEFTHELD_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LEFTHELD_9_SyncCell<T> {}
unsafe impl<T> Send for LEFTHELD_9_SyncCell<T> {}

unsafe fn __static_init_LEFTHELD_9() -> LEFTHELD_9_SyncCell<i32> {
    LEFTHELD_9_SyncCell(unsafe {  2 
    })
}

/// The static, initialised exactly once.
pub static LEFTHELD_9: std::sync::OnceLock<LEFTHELD_9_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LEFTHELD_9_get() -> &'static i32 {
    &LEFTHELD_9.get_or_init(|| unsafe { __static_init_LEFTHELD_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LEFTHELD_9_get_mut() -> &'static mut i32 {
    let cell = LEFTHELD_9.get_or_init(|| unsafe { __static_init_LEFTHELD_9() });
    &mut (*(cell as *const LEFTHELD_9_SyncCell<i32> as *mut LEFTHELD_9_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LEFTRELEASE_10_SyncCell<T>(T);
impl<T> std::ops::Deref for LEFTRELEASE_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LEFTRELEASE_10_SyncCell<T> {}
unsafe impl<T> Send for LEFTRELEASE_10_SyncCell<T> {}

unsafe fn __static_init_LEFTRELEASE_10() -> LEFTRELEASE_10_SyncCell<i32> {
    LEFTRELEASE_10_SyncCell(unsafe {  4 
    })
}

/// The static, initialised exactly once.
pub static LEFTRELEASE_10: std::sync::OnceLock<LEFTRELEASE_10_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LEFTRELEASE_10_get() -> &'static i32 {
    &LEFTRELEASE_10.get_or_init(|| unsafe { __static_init_LEFTRELEASE_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LEFTRELEASE_10_get_mut() -> &'static mut i32 {
    let cell = LEFTRELEASE_10.get_or_init(|| unsafe { __static_init_LEFTRELEASE_10() });
    &mut (*(cell as *const LEFTRELEASE_10_SyncCell<i32> as *mut LEFTRELEASE_10_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LEFTUP_11_SyncCell<T>(T);
impl<T> std::ops::Deref for LEFTUP_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LEFTUP_11_SyncCell<T> {}
unsafe impl<T> Send for LEFTUP_11_SyncCell<T> {}

unsafe fn __static_init_LEFTUP_11() -> LEFTUP_11_SyncCell<i32> {
    LEFTUP_11_SyncCell(unsafe {  8 
    })
}

/// The static, initialised exactly once.
pub static LEFTUP_11: std::sync::OnceLock<LEFTUP_11_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LEFTUP_11_get() -> &'static i32 {
    &LEFTUP_11.get_or_init(|| unsafe { __static_init_LEFTUP_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LEFTUP_11_get_mut() -> &'static mut i32 {
    let cell = LEFTUP_11.get_or_init(|| unsafe { __static_init_LEFTUP_11() });
    &mut (*(cell as *const LEFTUP_11_SyncCell<i32> as *mut LEFTUP_11_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RIGHTPRESS_12_SyncCell<T>(T);
impl<T> std::ops::Deref for RIGHTPRESS_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RIGHTPRESS_12_SyncCell<T> {}
unsafe impl<T> Send for RIGHTPRESS_12_SyncCell<T> {}

unsafe fn __static_init_RIGHTPRESS_12() -> RIGHTPRESS_12_SyncCell<i32> {
    RIGHTPRESS_12_SyncCell(unsafe {  16 
    })
}

/// The static, initialised exactly once.
pub static RIGHTPRESS_12: std::sync::OnceLock<RIGHTPRESS_12_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RIGHTPRESS_12_get() -> &'static i32 {
    &RIGHTPRESS_12.get_or_init(|| unsafe { __static_init_RIGHTPRESS_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RIGHTPRESS_12_get_mut() -> &'static mut i32 {
    let cell = RIGHTPRESS_12.get_or_init(|| unsafe { __static_init_RIGHTPRESS_12() });
    &mut (*(cell as *const RIGHTPRESS_12_SyncCell<i32> as *mut RIGHTPRESS_12_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RIGHTHELD_13_SyncCell<T>(T);
impl<T> std::ops::Deref for RIGHTHELD_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RIGHTHELD_13_SyncCell<T> {}
unsafe impl<T> Send for RIGHTHELD_13_SyncCell<T> {}

unsafe fn __static_init_RIGHTHELD_13() -> RIGHTHELD_13_SyncCell<i32> {
    RIGHTHELD_13_SyncCell(unsafe {  32 
    })
}

/// The static, initialised exactly once.
pub static RIGHTHELD_13: std::sync::OnceLock<RIGHTHELD_13_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RIGHTHELD_13_get() -> &'static i32 {
    &RIGHTHELD_13.get_or_init(|| unsafe { __static_init_RIGHTHELD_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RIGHTHELD_13_get_mut() -> &'static mut i32 {
    let cell = RIGHTHELD_13.get_or_init(|| unsafe { __static_init_RIGHTHELD_13() });
    &mut (*(cell as *const RIGHTHELD_13_SyncCell<i32> as *mut RIGHTHELD_13_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RIGHTRELEASE_14_SyncCell<T>(T);
impl<T> std::ops::Deref for RIGHTRELEASE_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RIGHTRELEASE_14_SyncCell<T> {}
unsafe impl<T> Send for RIGHTRELEASE_14_SyncCell<T> {}

unsafe fn __static_init_RIGHTRELEASE_14() -> RIGHTRELEASE_14_SyncCell<i32> {
    RIGHTRELEASE_14_SyncCell(unsafe {  64 
    })
}

/// The static, initialised exactly once.
pub static RIGHTRELEASE_14: std::sync::OnceLock<RIGHTRELEASE_14_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RIGHTRELEASE_14_get() -> &'static i32 {
    &RIGHTRELEASE_14.get_or_init(|| unsafe { __static_init_RIGHTRELEASE_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RIGHTRELEASE_14_get_mut() -> &'static mut i32 {
    let cell = RIGHTRELEASE_14.get_or_init(|| unsafe { __static_init_RIGHTRELEASE_14() });
    &mut (*(cell as *const RIGHTRELEASE_14_SyncCell<i32> as *mut RIGHTRELEASE_14_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RIGHTUP_15_SyncCell<T>(T);
impl<T> std::ops::Deref for RIGHTUP_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RIGHTUP_15_SyncCell<T> {}
unsafe impl<T> Send for RIGHTUP_15_SyncCell<T> {}

unsafe fn __static_init_RIGHTUP_15() -> RIGHTUP_15_SyncCell<i32> {
    RIGHTUP_15_SyncCell(unsafe {  128 
    })
}

/// The static, initialised exactly once.
pub static RIGHTUP_15: std::sync::OnceLock<RIGHTUP_15_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RIGHTUP_15_get() -> &'static i32 {
    &RIGHTUP_15.get_or_init(|| unsafe { __static_init_RIGHTUP_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RIGHTUP_15_get_mut() -> &'static mut i32 {
    let cell = RIGHTUP_15.get_or_init(|| unsafe { __static_init_RIGHTUP_15() });
    &mut (*(cell as *const RIGHTUP_15_SyncCell<i32> as *mut RIGHTUP_15_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KEYBOARD_INPUT_16_SyncCell<T>(T);
impl<T> std::ops::Deref for KEYBOARD_INPUT_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KEYBOARD_INPUT_16_SyncCell<T> {}
unsafe impl<T> Send for KEYBOARD_INPUT_16_SyncCell<T> {}

unsafe fn __static_init_KEYBOARD_INPUT_16() -> KEYBOARD_INPUT_16_SyncCell<i32> {
    KEYBOARD_INPUT_16_SyncCell(unsafe {  256 
    })
}

/// The static, initialised exactly once.
pub static KEYBOARD_INPUT_16: std::sync::OnceLock<KEYBOARD_INPUT_16_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KEYBOARD_INPUT_16_get() -> &'static i32 {
    &KEYBOARD_INPUT_16.get_or_init(|| unsafe { __static_init_KEYBOARD_INPUT_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KEYBOARD_INPUT_16_get_mut() -> &'static mut i32 {
    let cell = KEYBOARD_INPUT_16.get_or_init(|| unsafe { __static_init_KEYBOARD_INPUT_16() });
    &mut (*(cell as *const KEYBOARD_INPUT_16_SyncCell<i32> as *mut KEYBOARD_INPUT_16_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SHAPE_NORMAL_17_SyncCell<T>(T);
impl<T> std::ops::Deref for SHAPE_NORMAL_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SHAPE_NORMAL_17_SyncCell<T> {}
unsafe impl<T> Send for SHAPE_NORMAL_17_SyncCell<T> {}

unsafe fn __static_init_SHAPE_NORMAL_17() -> SHAPE_NORMAL_17_SyncCell<i32> {
    SHAPE_NORMAL_17_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static SHAPE_NORMAL_17: std::sync::OnceLock<SHAPE_NORMAL_17_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_NORMAL_17_get() -> &'static i32 {
    &SHAPE_NORMAL_17.get_or_init(|| unsafe { __static_init_SHAPE_NORMAL_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_NORMAL_17_get_mut() -> &'static mut i32 {
    let cell = SHAPE_NORMAL_17.get_or_init(|| unsafe { __static_init_SHAPE_NORMAL_17() });
    &mut (*(cell as *const SHAPE_NORMAL_17_SyncCell<i32> as *mut SHAPE_NORMAL_17_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SHAPE_WIN_REL_18_SyncCell<T>(T);
impl<T> std::ops::Deref for SHAPE_WIN_REL_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SHAPE_WIN_REL_18_SyncCell<T> {}
unsafe impl<T> Send for SHAPE_WIN_REL_18_SyncCell<T> {}

unsafe fn __static_init_SHAPE_WIN_REL_18() -> SHAPE_WIN_REL_18_SyncCell<i32> {
    SHAPE_WIN_REL_18_SyncCell(unsafe {  16 
    })
}

/// The static, initialised exactly once.
pub static SHAPE_WIN_REL_18: std::sync::OnceLock<SHAPE_WIN_REL_18_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_WIN_REL_18_get() -> &'static i32 {
    &SHAPE_WIN_REL_18.get_or_init(|| unsafe { __static_init_SHAPE_WIN_REL_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_WIN_REL_18_get_mut() -> &'static mut i32 {
    let cell = SHAPE_WIN_REL_18.get_or_init(|| unsafe { __static_init_SHAPE_WIN_REL_18() });
    &mut (*(cell as *const SHAPE_WIN_REL_18_SyncCell<i32> as *mut SHAPE_WIN_REL_18_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SHAPE_CENTER_19_SyncCell<T>(T);
impl<T> std::ops::Deref for SHAPE_CENTER_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SHAPE_CENTER_19_SyncCell<T> {}
unsafe impl<T> Send for SHAPE_CENTER_19_SyncCell<T> {}

unsafe fn __static_init_SHAPE_CENTER_19() -> SHAPE_CENTER_19_SyncCell<i32> {
    SHAPE_CENTER_19_SyncCell(unsafe {  32 
    })
}

/// The static, initialised exactly once.
pub static SHAPE_CENTER_19: std::sync::OnceLock<SHAPE_CENTER_19_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_CENTER_19_get() -> &'static i32 {
    &SHAPE_CENTER_19.get_or_init(|| unsafe { __static_init_SHAPE_CENTER_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_CENTER_19_get_mut() -> &'static mut i32 {
    let cell = SHAPE_CENTER_19.get_or_init(|| unsafe { __static_init_SHAPE_CENTER_19() });
    &mut (*(cell as *const SHAPE_CENTER_19_SyncCell<i32> as *mut SHAPE_CENTER_19_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SHAPE_FADING_20_SyncCell<T>(T);
impl<T> std::ops::Deref for SHAPE_FADING_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SHAPE_FADING_20_SyncCell<T> {}
unsafe impl<T> Send for SHAPE_FADING_20_SyncCell<T> {}

unsafe fn __static_init_SHAPE_FADING_20() -> SHAPE_FADING_20_SyncCell<i32> {
    SHAPE_FADING_20_SyncCell(unsafe {  256 
    })
}

/// The static, initialised exactly once.
pub static SHAPE_FADING_20: std::sync::OnceLock<SHAPE_FADING_20_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_FADING_20_get() -> &'static i32 {
    &SHAPE_FADING_20.get_or_init(|| unsafe { __static_init_SHAPE_FADING_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_FADING_20_get_mut() -> &'static mut i32 {
    let cell = SHAPE_FADING_20.get_or_init(|| unsafe { __static_init_SHAPE_FADING_20() });
    &mut (*(cell as *const SHAPE_FADING_20_SyncCell<i32> as *mut SHAPE_FADING_20_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SHAPE_GHOST_21_SyncCell<T>(T);
impl<T> std::ops::Deref for SHAPE_GHOST_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SHAPE_GHOST_21_SyncCell<T> {}
unsafe impl<T> Send for SHAPE_GHOST_21_SyncCell<T> {}

unsafe fn __static_init_SHAPE_GHOST_21() -> SHAPE_GHOST_21_SyncCell<i32> {
    SHAPE_GHOST_21_SyncCell(unsafe {  4096 
    })
}

/// The static, initialised exactly once.
pub static SHAPE_GHOST_21: std::sync::OnceLock<SHAPE_GHOST_21_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_GHOST_21_get() -> &'static i32 {
    &SHAPE_GHOST_21.get_or_init(|| unsafe { __static_init_SHAPE_GHOST_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_GHOST_21_get_mut() -> &'static mut i32 {
    let cell = SHAPE_GHOST_21.get_or_init(|| unsafe { __static_init_SHAPE_GHOST_21() });
    &mut (*(cell as *const SHAPE_GHOST_21_SyncCell<i32> as *mut SHAPE_GHOST_21_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VOX_DEPLOY_22_SyncCell<T>(T);
impl<T> std::ops::Deref for VOX_DEPLOY_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VOX_DEPLOY_22_SyncCell<T> {}
unsafe impl<T> Send for VOX_DEPLOY_22_SyncCell<T> {}

unsafe fn __static_init_VOX_DEPLOY_22() -> VOX_DEPLOY_22_SyncCell<i32> {
    VOX_DEPLOY_22_SyncCell(unsafe {  6 
    })
}

/// The static, initialised exactly once.
pub static VOX_DEPLOY_22: std::sync::OnceLock<VOX_DEPLOY_22_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VOX_DEPLOY_22_get() -> &'static i32 {
    &VOX_DEPLOY_22.get_or_init(|| unsafe { __static_init_VOX_DEPLOY_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VOX_DEPLOY_22_get_mut() -> &'static mut i32 {
    let cell = VOX_DEPLOY_22.get_or_init(|| unsafe { __static_init_VOX_DEPLOY_22() });
    &mut (*(cell as *const VOX_DEPLOY_22_SyncCell<i32> as *mut VOX_DEPLOY_22_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WAYPT_HOME_23_SyncCell<T>(T);
impl<T> std::ops::Deref for WAYPT_HOME_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WAYPT_HOME_23_SyncCell<T> {}
unsafe impl<T> Send for WAYPT_HOME_23_SyncCell<T> {}

unsafe fn __static_init_WAYPT_HOME_23() -> WAYPT_HOME_23_SyncCell<i32> {
    WAYPT_HOME_23_SyncCell(unsafe {  98 
    })
}

/// The static, initialised exactly once.
pub static WAYPT_HOME_23: std::sync::OnceLock<WAYPT_HOME_23_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WAYPT_HOME_23_get() -> &'static i32 {
    &WAYPT_HOME_23.get_or_init(|| unsafe { __static_init_WAYPT_HOME_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WAYPT_HOME_23_get_mut() -> &'static mut i32 {
    let cell = WAYPT_HOME_23.get_or_init(|| unsafe { __static_init_WAYPT_HOME_23() });
    &mut (*(cell as *const WAYPT_HOME_23_SyncCell<i32> as *mut WAYPT_HOME_23_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WAYPT_REINF_24_SyncCell<T>(T);
impl<T> std::ops::Deref for WAYPT_REINF_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WAYPT_REINF_24_SyncCell<T> {}
unsafe impl<T> Send for WAYPT_REINF_24_SyncCell<T> {}

unsafe fn __static_init_WAYPT_REINF_24() -> WAYPT_REINF_24_SyncCell<i32> {
    WAYPT_REINF_24_SyncCell(unsafe {  99 
    })
}

/// The static, initialised exactly once.
pub static WAYPT_REINF_24: std::sync::OnceLock<WAYPT_REINF_24_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WAYPT_REINF_24_get() -> &'static i32 {
    &WAYPT_REINF_24.get_or_init(|| unsafe { __static_init_WAYPT_REINF_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WAYPT_REINF_24_get_mut() -> &'static mut i32 {
    let cell = WAYPT_REINF_24.get_or_init(|| unsafe { __static_init_WAYPT_REINF_24() });
    &mut (*(cell as *const WAYPT_REINF_24_SyncCell<i32> as *mut WAYPT_REINF_24_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WAYPT_SPECIAL_25_SyncCell<T>(T);
impl<T> std::ops::Deref for WAYPT_SPECIAL_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WAYPT_SPECIAL_25_SyncCell<T> {}
unsafe impl<T> Send for WAYPT_SPECIAL_25_SyncCell<T> {}

unsafe fn __static_init_WAYPT_SPECIAL_25() -> WAYPT_SPECIAL_25_SyncCell<i32> {
    WAYPT_SPECIAL_25_SyncCell(unsafe {  100 
    })
}

/// The static, initialised exactly once.
pub static WAYPT_SPECIAL_25: std::sync::OnceLock<WAYPT_SPECIAL_25_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WAYPT_SPECIAL_25_get() -> &'static i32 {
    &WAYPT_SPECIAL_25.get_or_init(|| unsafe { __static_init_WAYPT_SPECIAL_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WAYPT_SPECIAL_25_get_mut() -> &'static mut i32 {
    let cell = WAYPT_SPECIAL_25.get_or_init(|| unsafe { __static_init_WAYPT_SPECIAL_25() });
    &mut (*(cell as *const WAYPT_SPECIAL_25_SyncCell<i32> as *mut WAYPT_SPECIAL_25_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WAYPT_COUNT_26_SyncCell<T>(T);
impl<T> std::ops::Deref for WAYPT_COUNT_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WAYPT_COUNT_26_SyncCell<T> {}
unsafe impl<T> Send for WAYPT_COUNT_26_SyncCell<T> {}

unsafe fn __static_init_WAYPT_COUNT_26() -> WAYPT_COUNT_26_SyncCell<i32> {
    WAYPT_COUNT_26_SyncCell(unsafe {  101 
    })
}

/// The static, initialised exactly once.
pub static WAYPT_COUNT_26: std::sync::OnceLock<WAYPT_COUNT_26_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WAYPT_COUNT_26_get() -> &'static i32 {
    &WAYPT_COUNT_26.get_or_init(|| unsafe { __static_init_WAYPT_COUNT_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WAYPT_COUNT_26_get_mut() -> &'static mut i32 {
    let cell = WAYPT_COUNT_26.get_or_init(|| unsafe { __static_init_WAYPT_COUNT_26() });
    &mut (*(cell as *const WAYPT_COUNT_26_SyncCell<i32> as *mut WAYPT_COUNT_26_SyncCell<i32>)).0
}
pub unsafe fn Cell_X_27(mut cell: i16) -> i32 {
    return ((cell as i32) & (127));
}
pub unsafe fn Cell_Y_28(mut cell: i16) -> i32 {
    return (((cell as i32) >> (7)) & (127));
}
pub unsafe fn XY_Cell_29(mut x: i32, mut y: i32) -> i16 {
    return ((((x) & (127)) | (((y) & (127)) << (7))) as i16);
}
pub unsafe fn XY_Coord_30(mut x: u16, mut y: u16) -> u32 {
    return ((((y as u32) << (16)) | (x as u32)) as u32);
}
pub unsafe fn Coord_X_31(mut coord: u32) -> u16 {
    return (((coord) & (65535_u32)) as u16);
}
pub unsafe fn Coord_Y_32(mut coord: u32) -> u16 {
    return ((((coord) >> (16)) & (65535_u32)) as u16);
}
pub unsafe fn Coord_Cell_33(mut coord: u32) -> i16 {
    return (unsafe {
        let _x: i32 = ((((coord) >> (8)) & (255_u32)) as i32);
        let _y: i32 = ((((coord) >> (24)) & (255_u32)) as i32);
        XY_Cell_29(_x, _y)
    });
}
pub unsafe fn Cell_Coord_34(mut cell: i16) -> u32 {
    let mut xraw: u32 = ((((unsafe { Cell_X_27(cell) }) as u32) << (8)) | (((256) / (2)) as u32));
    let mut yraw: u32 = ((((unsafe { Cell_Y_28(cell) }) as u32) << (8)) | (((256) / (2)) as u32));
    return (((xraw) | ((yraw) << (16))) as u32);
}
pub unsafe fn Coord_Add_35(mut c1: u32, mut c2: u32) -> u32 {
    let mut xraw: u32 = ((((((unsafe { Coord_X_31(c1) }) as i16) as i32)
        + (((unsafe { Coord_X_31(c2) }) as i16) as i32)) as u16) as u32);
    let mut yraw: u32 = ((((((unsafe { Coord_Y_32(c1) }) as i16) as i32)
        + (((unsafe { Coord_Y_32(c2) }) as i16) as i32)) as u16) as u32);
    return (((xraw) | ((yraw) << (16))) as u32);
}
pub unsafe fn Coord_Whole_36(mut coord: u32) -> u32 {
    return (((coord) & (4278255360_u32)) as u32);
}
pub unsafe fn Coord_Fraction_37(mut coord: u32) -> u32 {
    return (((coord) & (16711935_u32)) as u32);
}
pub unsafe fn Coord_XCell_38(mut coord: u32) -> i32 {
    return ((((coord) >> (8)) & (255_u32)) as i32);
}
pub unsafe fn Coord_YCell_39(mut coord: u32) -> i32 {
    return ((((coord) >> (24)) & (255_u32)) as i32);
}
pub unsafe fn Coord_XLepton_40(mut coord: u32) -> i32 {
    return (((coord) & (255_u32)) as i32);
}
pub unsafe fn Coord_YLepton_41(mut coord: u32) -> i32 {
    return ((((coord) >> (16)) & (255_u32)) as i32);
}
pub unsafe fn Cell_To_Lepton_42(mut cell_distance: i32) -> u16 {
    return ((((cell_distance as u8) as u32) << (8)) as u16);
}
pub unsafe fn Lepton_To_Cell_43(mut lepton_distance: u16) -> i32 {
    let mut cell: i32 = ((((lepton_distance as u32) >> (8)) & (255_u32)) as i32);
    if (((lepton_distance as i32) & (255)) >= ((256) / (2))) {
        cell += 1;
    }
    return cell;
}
pub unsafe fn Lepton_To_Pixel_44(mut lepton: u16) -> i32 {
    return ((((((lepton as i16) as i32) * (24)) + ((256) / (2)))
        - (if ((lepton as i32) < (0)) {
            ((256) - (1))
        } else {
            0
        }))
        / (256));
}
pub unsafe fn Pixel_To_Lepton_45(mut pixel: i32) -> u16 {
    return ((((((pixel) * (256)) + ((24) / (2)))
        - (if ((pixel) < (0)) { ((24) - (1)) } else { 0 }))
        / (24)) as u16);
}
pub unsafe fn XYP_Coord_46(mut x: i32, mut y: i32) -> u32 {
    return (unsafe {
        let _x: u16 = (unsafe { Pixel_To_Lepton_45(x) });
        let _y: u16 = (unsafe { Pixel_To_Lepton_45(y) });
        XY_Coord_30(_x, _y)
    });
}
pub unsafe fn Dir_Facing_47(mut facing: DirType) -> FacingType {
    return (((((((facing as i32) + (16)) as u8) as i32) & (255)) >> (5)) as FacingType);
}
pub unsafe fn Facing_Dir_48(mut facing: FacingType) -> DirType {
    return (((facing as i32) << (5)) as DirType);
}
pub unsafe fn Adjacent_Cell_49(mut cell: i16, mut dir: FacingType) -> i16 {
    return (((cell as i32)
        + ((*AdjacentCell_50_get_mut())
            [((dir as i32) & (7)) as usize] as i32)) as i16);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AdjacentCell_50_SyncCell<T>(T);
impl<T> std::ops::Deref for AdjacentCell_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AdjacentCell_50_SyncCell<T> {}
unsafe impl<T> Send for AdjacentCell_50_SyncCell<T> {}

unsafe fn __static_init_AdjacentCell_50() -> AdjacentCell_50_SyncCell<[i16; 8]> {
    AdjacentCell_50_SyncCell(unsafe { 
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
pub static AdjacentCell_50: std::sync::OnceLock<AdjacentCell_50_SyncCell<[i16; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AdjacentCell_50_get() -> &'static [i16; 8] {
    &AdjacentCell_50.get_or_init(|| unsafe { __static_init_AdjacentCell_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AdjacentCell_50_get_mut() -> &'static mut [i16; 8] {
    let cell = AdjacentCell_50.get_or_init(|| unsafe { __static_init_AdjacentCell_50() });
    &mut (*(cell as *const AdjacentCell_50_SyncCell<[i16; 8]> as *mut AdjacentCell_50_SyncCell<[i16; 8]>)).0
}
pub unsafe fn Adjacent_Cell_51(mut cell: i16, mut dir: DirType) -> i16 {
    return (unsafe { Adjacent_Cell_49(cell, (unsafe { Dir_Facing_47(dir) })) });
}
pub unsafe fn Distance_52(mut coord1: u32, mut coord2: u32) -> i32 {
    let mut diff1: i32 =
        (((unsafe { Coord_Y_32(coord1) }) as i32) - ((unsafe { Coord_Y_32(coord2) }) as i32));
    if ((diff1) < (0)) {
        diff1 = -diff1;
    }
    let mut diff2: i32 =
        (((unsafe { Coord_X_31(coord1) }) as i32) - ((unsafe { Coord_X_31(coord2) }) as i32));
    if ((diff2) < (0)) {
        diff2 = -diff2;
    }
    if ((diff1) > (diff2)) {
        return (((diff1 as u32).wrapping_add(((diff2 as u32).wrapping_div(2_u32)))) as i32);
    }
    return (((diff2 as u32).wrapping_add(((diff1 as u32).wrapping_div(2_u32)))) as i32);
}
pub unsafe fn List_Copy_53(mut source: *const i16, mut len: i32, mut dest: *mut i16) {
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
struct TARGET_NONE_54_SyncCell<T>(T);
impl<T> std::ops::Deref for TARGET_NONE_54_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TARGET_NONE_54_SyncCell<T> {}
unsafe impl<T> Send for TARGET_NONE_54_SyncCell<T> {}

unsafe fn __static_init_TARGET_NONE_54() -> TARGET_NONE_54_SyncCell<i32> {
    TARGET_NONE_54_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static TARGET_NONE_54: std::sync::OnceLock<TARGET_NONE_54_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TARGET_NONE_54_get() -> &'static i32 {
    &TARGET_NONE_54.get_or_init(|| unsafe { __static_init_TARGET_NONE_54() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TARGET_NONE_54_get_mut() -> &'static mut i32 {
    let cell = TARGET_NONE_54.get_or_init(|| unsafe { __static_init_TARGET_NONE_54() });
    &mut (*(cell as *const TARGET_NONE_54_SyncCell<i32> as *mut TARGET_NONE_54_SyncCell<i32>)).0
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
                let mut __tmp_0 = { ((*this).Buffer.as_mut_ptr() as *mut c_void) };
                let mut __tmp_1 = { (buffer).cast_const() };
                let mut __tmp_2 = {
                    (if ((size) < (::std::mem::size_of::<[u8; 65536]>() as i32)) {
                        size
                    } else {
                        (::std::mem::size_of::<[u8; 65536]>() as i32)
                    } as usize)
                };
                if __tmp_2 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, __tmp_2)
                }
                __tmp_0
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
pub struct DynamicVectorArrayClass_ObjectClass_ptr__20__0_ {
    pub Collection: [DynamicVectorClass_ObjectClass_ptr_; 20],
    pub Active: i32,
}
impl DynamicVectorArrayClass_ObjectClass_ptr__20__0_ {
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
impl Default for DynamicVectorArrayClass_ObjectClass_ptr__20__0_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorArrayClass_ObjectClass_ptr__20__0_ =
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
    pub UnitToTeleport: i32,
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
    pub TargetValue: i32,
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
pub unsafe fn As_Target(this: *const Self) -> i32 {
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
            (&raw const (*DummyType_186_get_mut())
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
            DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Add_7(
                &raw mut (*CurrentObject_63_get_mut()),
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
            DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Delete_9(
                &raw mut (*CurrentObject_63_get_mut()),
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
    pub TargetValue: i32,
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
pub unsafe fn In_Range(this: *const Self, mut target: i32, mut distance: i32) -> bool {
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
    pub TargetValue: i32,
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
    pub TargetValue: i32,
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
    pub TargetValue: i32,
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
    pub TargetValue: i32,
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
    pub TargetValue: i32,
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
    pub TargetValue: i32,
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
    pub TargetValue: i32,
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
    pub TargetValue: i32,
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
                        let mut after: bool = (((unsafe { Coord_Y_32(a) }) as i32)
                            > ((unsafe { Coord_Y_32(b) }) as i32))
                            || ((((unsafe { Coord_Y_32(a) }) as i32)
                                == ((unsafe { Coord_Y_32(b) }) as i32))
                                && (((unsafe { Coord_X_31(a) }) as i32)
                                    > ((unsafe { Coord_X_31(b) }) as i32)));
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
pub unsafe fn Is_Jamming(this: *const Self, mut house: *mut HouseClass) -> bool {
        return (*this).JammingFlag;
    }
pub unsafe fn Is_Mapped(this: *const Self, mut house: *mut HouseClass) -> bool {
        return (((((*this).MappedMask) >> (unsafe { House_Bit_192(house) })) & (1_u32))
            != (0_u32));
    }
pub unsafe fn Is_Visible(this: *const Self, mut house: *mut HouseClass) -> bool {
        return (((((*this).VisibleMask) >> (unsafe { House_Bit_192(house) })) & (1_u32))
            != (0_u32));
    }
pub unsafe fn Set_Mapped(this: *mut Self, mut house: *mut HouseClass, mut set: bool) {
        let mut bit: u32 = ((1_u32) << (unsafe { House_Bit_192(house) }));
        if set {
            (*this).MappedMask |= bit;
        } else {
            (*this).MappedMask &= !bit;
        }
    }
pub unsafe fn Set_Visible(this: *mut Self, mut house: *mut HouseClass, mut set: bool) {
        let mut bit: u32 = ((1_u32) << (unsafe { House_Bit_192(house) }));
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
        let mut rel: u32 = (unsafe { Coord_Fraction_37(coord) });
        if ((unsafe { Distance_52(rel, 8388736_u32) }) < (60)) {
            return 0;
        }
        let mut index: i32 = 0;
        if (((unsafe { Coord_X_31(rel) }) as i32) > (128)) {
            index |= 1;
        }
        if (((unsafe { Coord_Y_32(rel) }) as i32) > (128)) {
            index |= 2;
        }
        return ((index) + (1));
    }
pub unsafe fn Redraw_Objects(this: *mut Self, mut forced: bool) {
        (*this).RedrawCount.postfix_inc();
        (*this).LastRedrawArg = if forced { 1 } else { 0 };
    }
pub unsafe fn Draw_It_16(this: *mut Self, mut x: i32, mut y: i32) {
        (*this).DrawCount.postfix_inc();
        (*this).LastDrawX = x;
        (*this).LastDrawY = y;
        (*this).LastDrawFlag = 0;
    }
pub unsafe fn Draw_It_17(this: *mut Self, mut x: i32, mut y: i32, mut flag: bool) {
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
    pub Data: [u8; 256],
}
impl PaletteClass {
    pub unsafe fn Get_Data_2(this: *mut Self) -> *mut u8 {
        return (*this).Data.as_mut_ptr();
    }
    pub unsafe fn Get_Data_3(this: *const Self) -> *const u8 {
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
            Copy_Name_79(_dst, name, _cap)
        });
    }
pub unsafe fn Cache(this: *mut Self, mut buffer: *mut c_void) -> bool {
        (*this).CacheCount.postfix_inc();
        return (((*this).CacheResult) != (0));
    }
pub unsafe fn Retrieve(mut name: *const c_char) -> *const c_void {
        (*Stub_RetrieveCount_136_get_mut()).postfix_inc();
        (unsafe {
            let _dst: *mut c_char =
                (*Stub_LastRetrieveName_137_get_mut())
                    .as_mut_ptr();
            let _cap: i32 = (::std::mem::size_of::<[c_char; 64]>() as i32);
            Copy_Name_79(_dst, name, _cap)
        });
        return ((unsafe { Dummy_Iconset_Ptr_204() }) as *const c_void);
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
            Copy_Name_79(_dst, name, _cap)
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
    pub Param1: i32,
    pub Param2: i32,
}
impl EventClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut type_: EventClass_EventType,
        mut id: RTTIType,
        mut cell: i16,
    ) {
        (&raw mut (*this).Type).write((type_ as i32));
        (&raw mut (*this).Param1).write((id as i32));
        (&raw mut (*this).Param2).write((cell as i32));
    }
    pub unsafe fn construct_2(this: *mut Self, mut type_: EventClass_EventType, mut target: i32) {
        (&raw mut (*this).Type).write((type_ as i32));
        (&raw mut (*this).Param1).write((target as i32));
        (&raw mut (*this).Param2).write(0);
    }
    pub unsafe fn construct_3(this: *mut Self, mut type_: EventClass_EventType, mut cell: i16) {
        (&raw mut (*this).Type).write((type_ as i32));
        (&raw mut (*this).Param1).write((cell as i32));
        (&raw mut (*this).Param2).write(0);
    }
    pub unsafe fn construct_4(
        this: *mut Self,
        mut type_: EventClass_EventType,
        mut special: SpecialWeaponType,
        mut cell: i16,
    ) {
        (&raw mut (*this).Type).write((type_ as i32));
        (&raw mut (*this).Param1).write((special as i32));
        (&raw mut (*this).Param2).write((cell as i32));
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
        (*this).Last.Param1 = 0;
        (*this).Last.Param2 = 0;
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
    pub TotalValue: i32,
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
}
impl MapClass {
pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        (&raw mut (*this).MapCellX).write(0_i32);
        (&raw mut (*this).MapCellY).write(0_i32);
        (&raw mut (*this).MapCellWidth).write(0_i32);
        (&raw mut (*this).MapCellHeight).write(0_i32);
        (&raw mut (*this).TotalValue).write(0_i32);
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
    }
pub unsafe fn Get_Mouse_Shape(this: *const Self) -> MouseType {
        return MouseType_MOUSE_NORMAL;
    }
pub unsafe fn Code_Pointers(this: *mut Self) {}
pub unsafe fn Decode_Pointers(this: *mut Self) {}
pub unsafe fn operator_index_25(this: *mut Self, mut coord: u32) -> *mut CellClass {
        return &mut (*(unsafe {
            VectorClass_CellClass_::operator_index_6(
                &raw mut (*this).Array,
                ((unsafe { Coord_Cell_33(coord) }) as i32),
            )
        }));
    }
pub unsafe fn operator_index_26(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return &mut (*(unsafe {
            VectorClass_CellClass_::operator_index_6(&raw mut (*this).Array, (cell as i32))
        }));
    }
pub unsafe fn operator_index_27(this: *const Self, mut coord: u32) -> *const CellClass {
        return &(*(unsafe {
            VectorClass_CellClass_::operator_index_7(
                &raw const (*this).Array,
                ((unsafe { Coord_Cell_33(coord) }) as i32),
            )
        }));
    }
pub unsafe fn operator_index_28(this: *const Self, mut cell: i16) -> *const CellClass {
        return &(*(unsafe {
            VectorClass_CellClass_::operator_index_7(&raw const (*this).Array, (cell as i32))
        }));
    }
pub unsafe fn ID_29(this: *mut Self, mut ptr: *const CellClass) -> i32 {
        return (unsafe { VectorClass_CellClass_::ID_8(&raw const (*this).Array, ptr) });
    }
pub unsafe fn ID_30(this: *mut Self, mut ptr: *const CellClass) -> i32 {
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
        (*Buttons_97_get_mut()) = (gadget);
    }
pub unsafe fn Remove_A_Button(this: *mut Self, gadget: *mut GadgetClass) {
        if ((*Buttons_97_get_mut()) == (gadget)) {
            (*Buttons_97_get_mut()) = std::ptr::null_mut();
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
        let mut x: i32 = (unsafe { Cell_X_27(cell) });
        let mut y: i32 = (unsafe { Cell_Y_28(cell) });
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
    pub TotalValue: i32,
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
    pub TacticalCoord: u32,
    pub TacLeptonWidth: u16,
    pub TacLeptonHeight: u16,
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
    pub IsTargettingMode: SpecialWeaponType,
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
pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        (&raw mut (*this).TacticalCoord).write(0_u32);
        (&raw mut (*this).TacLeptonWidth).write(0_u16);
        (&raw mut (*this).TacLeptonHeight).write(0_u16);
        (&raw mut (*this).ZoneCell).write(0_i16);
        (&raw mut (*this).ZoneOffset).write(0_i16);
        (&raw mut (*this).CursorSize).write(std::ptr::null());
        (&raw mut (*this).CursorShapeSave).write([0_i16; 256]);
        (&raw mut (*this).ProximityCheck).write(false);
        (&raw mut (*this).PendingObjectPtr).write(std::ptr::null_mut());
        (&raw mut (*this).PendingObject).write(std::ptr::null());
        (&raw mut (*this).PendingHouse).write((0 as c_char));
        (&raw mut (*this).TacPixelX).write(0_i32);
        (&raw mut (*this).TacPixelY).write(0_i32);
        (&raw mut (*this).DesiredTacticalCoord).write(0_u32);
        (&raw mut (*this).IsToRedraw).write(0_u32);
        (&raw mut (*this).IsRepairMode).write(0_u32);
        (&raw mut (*this).IsSellMode).write(0_u32);
        (&raw mut (*this).IsTargettingMode).write((0 as c_char));
        (&raw mut (*this).IsRubberBand).write(0_u32);
        (&raw mut (*this).IsTentative).write(0_u32);
        (&raw mut (*this).IsShadowPresent).write(0_u32);
        (&raw mut (*this).BandX).write(0_i32);
        (&raw mut (*this).BandY).write(0_i32);
        (&raw mut (*this).NewX).write(0_i32);
        (&raw mut (*this).NewY).write(0_i32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 1024]);
    }
pub unsafe fn Help_Text(
        this: *mut Self,
        mut _a0: i32,
        mut _a1: i32,
        mut _a2: i32,
        mut _a3: i32,
        mut _a4: bool,
    ) {
    }
pub unsafe fn Put_Place_Back(this: *mut Self, mut _a0: *mut TechnoClass) {}
pub unsafe fn Is_Cell_Flagged(this: *const Self, mut cell: i16) -> bool {
        return (unsafe {
            BooleanVectorClass::Is_True(
                &raw const (*CellRedraw_122_get_mut()),
                (cell as i32),
            )
        });
    }
pub unsafe fn Get_Mouse_Shape(this: *const Self) -> MouseType {
        return MouseType_MOUSE_NORMAL;
    }
pub unsafe fn One_Time(this: *mut Self) {
        (unsafe { MapClass::One_Time(this as *mut MapClass) });
        (unsafe {
            BooleanVectorClass::Resize(
                &raw mut (*CellRedraw_122_get_mut()),
                (((128) * (128)) as u32),
            )
        });
        {
            let mut layer: LayerType = LayerType_LAYER_FIRST;
            'loop_: while ((layer as i32) < (LayerType_LAYER_COUNT as i32)) {
                'for_body: {
                    (unsafe {
                        LayerClass::One_Time(
                            &raw mut (*Layer_104_get_mut())
                                [(layer) as usize],
                        )
                    });
                }
                (unsafe {
                    let _n: *mut LayerType = &mut layer;
                    operator_post_inc_3(_n, 0)
                });
            }
        }
        (*TransIconset_115_get_mut()) =
            (unsafe { MFCD::Retrieve(c"TRANS.ICN".as_ptr()) });
        let mut file: RawFileClass = std::mem::zeroed();
    RawFileClass::construct(&raw mut file, c"SHADOW.SHP".as_ptr());
        if (unsafe { RawFileClass::Is_Available(&raw const file) }) {
            (*ShadowShapes_120_get_mut()) =
                (unsafe { Load_Alloc_Data_205(&mut file) });
        } else {
            (*ShadowShapes_120_get_mut()) =
                (unsafe { MFCD::Retrieve(c"SHADOW.SHP".as_ptr()) });
        }
        (unsafe { DisplayClass::Set_View_Dimensions(this, 0, 0, -1_i32, -1_i32) });
    }
pub unsafe fn Init_Clear(this: *mut Self) {
        (unsafe { MapClass::Init_Clear(this as *mut MapClass) });
        (*this).PendingObjectPtr = std::ptr::null_mut();
        (*this).PendingObject = std::ptr::null();
        (*this).PendingHouse = HousesType_HOUSE_NONE;
        (*this).CursorSize = std::ptr::null();
        (*this).IsTargettingMode = SpecialWeaponType_SPC_NONE;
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
                            &raw mut (*Layer_104_get_mut())
                                [(layer) as usize],
                        )
                    });
                }
                (unsafe {
                    let _n: *mut LayerType = &mut layer;
                    operator_post_inc_3(_n, 0)
                });
            }
        }
    }
pub unsafe fn Init_IO(this: *mut Self) {
        (unsafe { MapClass::Init_IO(this as *mut MapClass) });
        if !(*Debug_Map_83_get_mut()) {
            (unsafe {
                GadgetClass::Zap(
                    &raw mut (*(TacButton_119_get_mut() as *mut DisplayClass_TacticalClass as *mut GadgetClass)),
                )
            });
            (unsafe {
                MapClass::Add_A_Button(this as *mut MapClass,
                    (TacButton_119_get_mut() as *mut DisplayClass_TacticalClass as *mut GadgetClass),
                )
            });
        }
    }
pub unsafe fn Init_Theater(this: *mut Self, mut theater: TheaterType) {
        let mut fullname: [c_char; 16] = [(0 as c_char); 16];
        (unsafe { MapClass::Init_Theater(this as *mut MapClass, theater) });
        (*Scen_82_get_mut()).Theater = theater;
        (unsafe {
            cnc_sprintf(
                fullname.as_mut_ptr(),
                c"%s.MIX".as_ptr(),
                Box::new([
                    CrtArg::Str(
                        ((*Theaters_75_get_mut())
                            [(theater) as usize]
                            .Root
                            .as_ptr()),
                    ),
                ]),
            )
        });
        if (((*Scen_82_get_mut()).Theater as i32)
            != ((*LastTheater_78_get_mut()) as i32))
        {
            if !((*TheaterData_80_get_mut()).is_null()) {
                {
                    let mut __p = (*TheaterData_80_get_mut());
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
            }
            (*TheaterData_80_get_mut()) = {
                let mut __p: *mut MFCD = Box::leak(Box::new(std::mem::zeroed()));
                MFCD::construct_1(
                    __p,
                    (fullname.as_mut_ptr()).cast_const(),
                    ((&raw mut (*FastKey_77_get_mut())
                        as *mut *mut c_void) as *mut c_void),
                );
                __p
            };
            ();
            let mut theaterload: bool = (unsafe {
                MFCD::Cache(
                    &raw mut (*(*TheaterData_80_get_mut())),
                    ((*TheaterBuffer_76_get_mut())
                        as *mut c_void),
                )
            });
            ();
        }
        (unsafe {
            cnc_sprintf(
                fullname.as_mut_ptr(),
                c"%s.PAL".as_ptr(),
                Box::new([
                    CrtArg::Str(
                        ((*Theaters_75_get_mut())
                            [(theater) as usize]
                            .Root
                            .as_ptr()),
                    ),
                ]),
            )
        });
        let mut ptr: *const PaletteClass =
            ((unsafe { MFCD::Retrieve((fullname.as_mut_ptr()).cast_const()) })
                as *mut PaletteClass)
                .cast_const();
        (*GamePalette_72_get_mut()) = (*ptr);
        (*OriginalPalette_73_get_mut()) =
            (*GamePalette_72_get_mut());
        (unsafe {
            Build_Fading_Table_195(
                (unsafe {
                    PaletteClass::Get_Data_2(
                        &raw mut (*GamePalette_72_get_mut()),
                    )
                })
                .cast_const(),
                (*FadingGreen_109_get_mut()).as_mut_ptr(),
                (ColorType_GREEN as i32),
                110,
            )
        });
        (unsafe {
            Build_Fading_Table_195(
                (unsafe {
                    PaletteClass::Get_Data_2(
                        &raw mut (*GamePalette_72_get_mut()),
                    )
                })
                .cast_const(),
                (*FadingYellow_110_get_mut()).as_mut_ptr(),
                (ColorType_YELLOW as i32),
                140,
            )
        });
        (unsafe {
            Build_Fading_Table_195(
                (unsafe {
                    PaletteClass::Get_Data_2(
                        &raw mut (*GamePalette_72_get_mut()),
                    )
                })
                .cast_const(),
                (*FadingRed_111_get_mut()).as_mut_ptr(),
                (ColorType_RED as i32),
                140,
            )
        });
        (unsafe {
            Build_Translucent_Table_199(
                &(*GamePalette_72_get_mut()),
                (&(*MouseCols_226_get_mut())[(0) as usize]
                    as *const TLucentType),
                4,
                (*MouseTranslucentTable_114_get_mut())
                    .as_mut_ptr(),
            )
        });
        (unsafe {
            Build_Translucent_Table_199(
                &(*GamePalette_72_get_mut()),
                (&(*MagicCols_227_get_mut())[(0) as usize]
                    as *const TLucentType),
                13,
                (*TranslucentTable_112_get_mut()).as_mut_ptr(),
            )
        });
        (unsafe {
            Build_Translucent_Table_199(
                &(*GamePalette_72_get_mut()),
                (&(*WhiteCols_228_get_mut())[(0) as usize]
                    as *const TLucentType),
                1,
                (*WhiteTranslucentTable_113_get_mut())
                    .as_mut_ptr(),
            )
        });
        (unsafe {
            Build_Translucent_Table_199(
                &(*GamePalette_72_get_mut()),
                (&(*ShadowCols_229_get_mut())[(0) as usize]
                    as *const TLucentType),
                4,
                (*ShadowTrans_121_get_mut()).as_mut_ptr(),
            )
        });
        (unsafe {
            Conquer_Build_Translucent_Table_200(
                &(*GamePalette_72_get_mut()),
                (&(*UShadowColsAir_231_get_mut())[(0) as usize]
                    as *const TLucentType),
                1,
                (*UnitShadowAir_117_get_mut()).as_mut_ptr(),
            )
        });
        {
            if ::std::mem::size_of::<[u8; 256]>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    ((*ColorRemaps_74_get_mut())
                        [(PlayerColorType_PCOLOR_GOLD) as usize]
                        .RemapTable
                        .as_mut_ptr() as *const c_void),
                    ((&mut (*UnitShadowAir_117_get_mut())
                        [(256) as usize] as *mut u8) as *mut c_void),
                    ::std::mem::size_of::<[u8; 256]>(),
                )
            }
            ((&mut (*UnitShadowAir_117_get_mut())
                [(256) as usize] as *mut u8) as *mut c_void)
        };
        if ((theater as i32) == (TheaterType_THEATER_SNOW as i32)) {
            (unsafe {
                Conquer_Build_Translucent_Table_200(
                    &(*GamePalette_72_get_mut()),
                    (&(*UShadowColsSnow_232_get_mut())
                        [(0) as usize] as *const TLucentType),
                    1,
                    (*UnitShadow_116_get_mut()).as_mut_ptr(),
                )
            });
        } else {
            (unsafe {
                Conquer_Build_Translucent_Table_200(
                    &(*GamePalette_72_get_mut()),
                    (&(*UShadowCols_230_get_mut())
                        [(0) as usize] as *const TLucentType),
                    1,
                    (*UnitShadow_116_get_mut()).as_mut_ptr(),
                )
            });
        }
        if ((theater as i32) == (TheaterType_THEATER_SNOW as i32)) {
            (unsafe {
                Conquer_Build_Fading_Table_196(
                    &(*GamePalette_72_get_mut()),
                    (*FadingShade_106_get_mut()).as_mut_ptr(),
                    (ColorType_BLACK as i32),
                    75,
                )
            });
        } else {
            (unsafe {
                Conquer_Build_Fading_Table_196(
                    &(*GamePalette_72_get_mut()),
                    (*FadingShade_106_get_mut()).as_mut_ptr(),
                    (ColorType_BLACK as i32),
                    130,
                )
            });
        }
        (unsafe {
            Conquer_Build_Fading_Table_196(
                &(*GamePalette_72_get_mut()),
                (*FadingLight_108_get_mut()).as_mut_ptr(),
                (ColorType_WHITE as i32),
                85,
            )
        });
        (unsafe {
            Conquer_Build_Fading_Table_196(
                &(*GamePalette_72_get_mut()),
                (&mut (*SpecialGhost_118_get_mut())
                    [(256) as usize] as *mut u8),
                (ColorType_BLACK as i32),
                100,
            )
        });
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (256)) {
                'for_body: {
                    (*SpecialGhost_118_get_mut())
                        [(index) as usize] = 0_u8;
                }
                index.postfix_inc();
            }
        }
        (unsafe {
            Make_Fading_Table_197(
                &(*GamePalette_72_get_mut()),
                (*FadingBrighten_105_get_mut()).as_mut_ptr(),
                (ColorType_WHITE as i32),
                25,
            )
        });
        (unsafe {
            Make_Fading_Table_197(
                &(*GamePalette_72_get_mut()),
                (*FadingWayDark_107_get_mut()).as_mut_ptr(),
                (ColorType_GREY as i32),
                192,
            )
        });
        (unsafe {
            OptionsClass::Fixup_Palette(
                &raw mut (*Options_93_get_mut()),
            )
        });
    }
pub unsafe fn Text_Overlap_List(
        this: *const Self,
        mut text: *const c_char,
        mut x: i32,
        mut y: i32,
    ) -> *const i16 {
        let mut count: i32 = (((::std::mem::size_of::<[i16; 60]>() as usize)
            .wrapping_div((::std::mem::size_of::<i16>() as usize)))
            as i32);
        if !((text).is_null()) {
            let mut ptr: *mut i16 =
                (&mut (*_list_234_get_mut())[(0) as usize]
                    as *mut i16);
            let mut len: i32 = ((unsafe { String_Pixel_Width_162(text) }) + (24));
            let mut right: i32 =
                (((*this).TacPixelX) + (unsafe { Lepton_To_Pixel_44((*this).TacLeptonWidth) }));
            if (((x) + (len))
                >= (((*this).TacPixelX) + (unsafe { Lepton_To_Pixel_44((*this).TacLeptonWidth) })))
            {
                len = ((right) - (x));
                (*ptr.postfix_inc()) = 32766_i16;
                count.postfix_dec();
            }
            if ((x) <= (right)) {
                let mut ul: i16 = (unsafe { DisplayClass::Click_Cell_Calc(this, x, ((y) - (1))) });
                let mut lr: i16 = (unsafe {
                    let _y: i32 = (unsafe {
                        let _low: i32 = (*this).TacPixelY;
                        let _high: i32 = ((((*this).TacPixelY)
                            + (unsafe { Lepton_To_Pixel_44((*this).TacLeptonHeight) }))
                            - (1));
                        Bound_222(((y) + (24)), _low, _high)
                    });
                    DisplayClass::Click_Cell_Calc(this, (((x) + (len)) - (1)), _y)
                });
                if ((ul as i32) == (-1_i32)) {
                    ul = (unsafe { DisplayClass::Click_Cell_Calc(this, x, y) });
                }
                if ((ul as i32) != (-1_i32)) && ((lr as i32) != (-1_i32)) {
                    {
                        let mut yy: i32 = (unsafe { Cell_Y_28(ul) });
                        'loop_: while ((yy) <= (unsafe { Cell_Y_28(lr) })) {
                            'for_body: {
                                {
                                    let mut xx: i32 = (unsafe { Cell_X_27(ul) });
                                    'loop__5: while ((xx) <= (unsafe { Cell_X_27(lr) })) {
                                        'for_body_4: {
                                            (*ptr.postfix_inc()) =
                                                ((((unsafe { XY_Cell_29(xx, yy) }) as i32)
                                                    - ((unsafe {
                                                        Coord_Cell_33((*this).TacticalCoord)
                                                    })
                                                        as i32))
                                                    as i16);
                                            count.postfix_dec();
                                            if ((count) < (2)) {
                                                break 'loop__5;
                                            }
                                        }
                                        xx.postfix_inc();
                                    }
                                }
                                if ((count) < (2)) {
                                    break 'loop_;
                                }
                            }
                            yy.postfix_inc();
                        }
                    }
                }
            }
            (*ptr) = 32767_i16;
        }
        return ((*_list_234_get_mut()).as_mut_ptr())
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
            (*this).TacLeptonWidth = (unsafe {
                Pixel_To_Lepton_45(
                    ((unsafe {
                        GraphicBufferClass::Get_Width(
                            &raw const (*SeenBuff_68_get_mut()),
                        )
                    }) - (x)),
                )
            });
        } else {
            (*this).TacLeptonWidth = (((width) * (256)) as u16);
        }
        if ((height) == (-1_i32)) {
            (*this).TacLeptonHeight = (unsafe {
                Pixel_To_Lepton_45(
                    ((unsafe {
                        GraphicBufferClass::Get_Height(
                            &raw const (*SeenBuff_68_get_mut()),
                        )
                    }) - (y)),
                )
            });
        } else {
            (*this).TacLeptonHeight = (((height) * (256)) as u16);
        }
        let mut xx: i32 = 0;
        let mut yy: i32 = 0;
        (unsafe {
            let _w: i32 = ((*this).TacLeptonWidth as i32);
            let _h: i32 = ((*this).TacLeptonHeight as i32);
            let _width: i32 = (((*this).MapCellWidth) * (256));
            let _height: i32 = (((*this).MapCellHeight) * (256));
            Confine_Rect_156(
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
                XY_Coord_30(_x, _y)
            });
            DisplayClass::Set_Tactical_Position(this, _coord)
        });
        (*this).TacPixelX = x;
        (*this).TacPixelY = y;
        (*WindowList_89_get_mut())
            [(WindowNumberType_WINDOW_TACTICAL) as usize][(WindowIndexType_WINDOWX) as usize] = x;
        (*WindowList_89_get_mut())
            [(WindowNumberType_WINDOW_TACTICAL) as usize][(WindowIndexType_WINDOWY) as usize] = y;
        (*WindowList_89_get_mut())
            [(WindowNumberType_WINDOW_TACTICAL) as usize][(WindowIndexType_WINDOWWIDTH) as usize] =
            (unsafe { Lepton_To_Pixel_44((*this).TacLeptonWidth) });
        (*WindowList_89_get_mut())
            [(WindowNumberType_WINDOW_TACTICAL) as usize]
            [(WindowIndexType_WINDOWHEIGHT) as usize] =
            (unsafe { Lepton_To_Pixel_44((*this).TacLeptonHeight) });
        if (((*Window_90_get_mut()) as i32)
            == (WindowNumberType_WINDOW_TACTICAL as i32))
        {
            (unsafe { Change_Window_216(0) });
            (unsafe {
                Change_Window_216(
                    ((*Window_90_get_mut()) as i32),
                )
            });
        }
        (*this).IsToRedraw = (true as u32);
        (unsafe { MapClass::Flag_To_Redraw(this as *mut MapClass, false) });
        (*TacButton_119_get_mut()).X = (*this).TacPixelX;
        (*TacButton_119_get_mut()).Y = (*this).TacPixelY;
        (*TacButton_119_get_mut()).Width =
            (unsafe { Lepton_To_Pixel_44((*this).TacLeptonWidth) });
        (*TacButton_119_get_mut()).Height =
            (unsafe { Lepton_To_Pixel_44((*this).TacLeptonHeight) });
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
                let mut __tmp_0 = { (list as *const c_void) };
                if ::std::mem::size_of::<[i16; 50]>() != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        __tmp_0,
                        ((*_list_235_get_mut()).as_mut_ptr()
                            as *mut c_void),
                        ::std::mem::size_of::<[i16; 50]>(),
                    )
                }
                ((*_list_235_get_mut()).as_mut_ptr()
                    as *mut c_void)
            };
            (*this).CursorSize = ((*_list_235_get_mut())
                .as_mut_ptr())
            .cast_const();
            (unsafe {
                let _list: *const i16 = (*this).CursorSize;
                DisplayClass::Get_Occupy_Dimensions((this).cast_const(), &mut w, &mut h, _list)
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
        this: *const Self,
        mut object: *const ObjectTypeClass,
        mut house: HousesType,
        mut list: *const i16,
        mut trycell: i16,
    ) -> bool {
        let mut ptr: *const i16 = std::ptr::null();
        let mut retval: i32 = -1_i32;
        let mut noradar: bool = false;
        let mut shipyard: bool = false;
        if ((house as i32)
            == ((*(*(*PlayerPtr_56_get_mut())).Class).House
                as i32))
        {
            (*PassedProximity_85_get_mut()) = false;
        }
        if (*Debug_Map_83_get_mut()) {
            return (true);
        }
        if ((list).is_null()) || ((trycell as i32) == (0)) {
            return (true);
        }
        if ((object).is_null())
            || (((unsafe { ObjectTypeClass::What_Am_I(&raw const (*(object as *const ObjectTypeClass))) }) as i32)
                != (RTTIType_RTTI_BUILDINGTYPE as i32))
        {
            return (true);
        }
        let mut building: *const BuildingTypeClass = (object as *const BuildingTypeClass);
        ptr = list;
        let mut cell: i16 = trycell;
        if (((*building).Adjacent) == (1)) {
            'loop_: while (((*ptr) as i32) != (32767)) && ((retval) == (-1_i32)) {
                cell = (((trycell as i32) + ((*ptr.postfix_inc()) as i32)) as i16);
                if !(unsafe { MapClass::In_Radar(this as *mut MapClass, cell) }) {
                    retval = (false as i32);
                    noradar = true;
                    break;
                }
                {
                    let mut facing: FacingType = FacingType_FACING_FIRST;
                    'loop__6: while ((facing as i32) < (FacingType_FACING_COUNT as i32)) {
                        'for_body: {
                            let mut newcell: i16 = (unsafe { Adjacent_Cell_49(cell, facing) });
                            if !(unsafe { MapClass::In_Radar(this as *mut MapClass, newcell) }) {
                                break 'for_body;
                            }
                            let mut base: *mut BuildingClass = (unsafe {
                                CellClass::Cell_Building(
                                    &raw const (*(unsafe {
                                        MapClass::operator_index_28(&raw const (*(this as *const MapClass)), newcell)
                                    })),
                                )
                            });
                            if ((*building).IsWall)
                                || ((((*(unsafe {
                                    MapClass::operator_index_28(&raw const (*(this as *const MapClass)), newcell)
                                }))
                                .Smudge as i32)
                                    != (SmudgeType_SMUDGE_NONE as i32))
                                    && ((*(unsafe {
                                        SmudgeTypeClass::As_Reference(
                                            (*(unsafe {
                                                MapClass::operator_index_28(&raw const (*(this as *const MapClass)),
                                                    newcell,
                                                )
                                            }))
                                            .Smudge,
                                        )
                                    }))
                                    .IsBib))
                            {
                                if (((*(unsafe {
                                    MapClass::operator_index_28(&raw const (*(this as *const MapClass)), newcell)
                                }))
                                .Owner as i32)
                                    == (house as i32))
                                {
                                    retval = (true as i32);
                                    break 'loop__6;
                                }
                            }
                            if ((!((base).is_null()))
                                && (((*(*(*base).House).Class).House as i32) == (house as i32)))
                                && ((*(*base).Class).IsBase)
                            {
                                retval = (true as i32);
                                break 'loop__6;
                            }
                            if ((retval) != (-1_i32)) {
                                break 'loop__6;
                            }
                            {
                                let mut newface: FacingType = FacingType_FACING_N;
                                'loop__7: while ((newface as i32) < (FacingType_FACING_COUNT as i32))
                                {
                                    'for_body_5: {
                                        let mut newercell: i16 =
                                            (unsafe { Adjacent_Cell_49(newcell, newface) });
                                        if ((*building).IsWall)
                                            || ((((*(unsafe {
                                                MapClass::operator_index_28(&raw const (*(this as *const MapClass)),
                                                    newercell,
                                                )
                                            }))
                                            .Smudge
                                                as i32)
                                                != (SmudgeType_SMUDGE_NONE as i32))
                                                && ((*(unsafe {
                                                    SmudgeTypeClass::As_Reference(
                                                        (*(unsafe {
                                                            MapClass::operator_index_28(&raw const (*(this as *const MapClass)),
                                                                newercell,
                                                            )
                                                        }))
                                                        .Smudge,
                                                    )
                                                }))
                                                .IsBib))
                                        {
                                            if (((*(unsafe {
                                                MapClass::operator_index_28(&raw const (*(this as *const MapClass)),
                                                    newercell,
                                                )
                                            }))
                                            .Owner
                                                as i32)
                                                == (house as i32))
                                            {
                                                retval = (true as i32);
                                                break 'loop__7;
                                            }
                                        }
                                        let mut newbase: *mut TechnoClass = (unsafe {
                                            CellClass::Cell_Techno(
                                                &raw const (*(unsafe {
                                                    MapClass::operator_index_28(&raw const (*(this as *const MapClass)),
                                                        newercell,
                                                    )
                                                })),
                                            )
                                        });
                                        if (((!((newbase).is_null()))
                                            && (((unsafe {
                                                ObjectClass::What_Am_I(&raw const (*(newbase as *const ObjectClass)))
                                            })
                                                as i32)
                                                == (RTTIType_RTTI_BUILDING as i32)))
                                            && (((*(*(*newbase).House).Class).House as i32)
                                                == (house as i32)))
                                            && ((*(*(newbase as *const BuildingClass)).Class)
                                                .IsBase)
                                        {
                                            retval = (true as i32);
                                            break 'loop__7;
                                        }
                                    }
                                    (unsafe {
                                        let _n: *mut FacingType = &mut newface;
                                        operator_post_inc_7(_n, 0)
                                    });
                                }
                            }
                            if ((retval) != (-1_i32)) {
                                break 'loop__6;
                            }
                        }
                        (unsafe {
                            let _n: *mut FacingType = &mut facing;
                            operator_post_inc_7(_n, 0)
                        });
                    }
                }
            }
        }
        if ((retval) == (-1_i32)) {
            retval = (false as i32);
        }
        if ((house as i32)
            == ((*(*(*PlayerPtr_56_get_mut())).Class).House
                as i32))
        {
            (*PassedProximity_85_get_mut()) =
                ((retval) != (false as i32));
        }
        if ((!(retval != 0)) && (!(noradar)))
            && (((unsafe { ObjectTypeClass::What_Am_I(&raw const (*(object as *const ObjectTypeClass))) }) as i32)
                == (RTTIType_RTTI_BUILDINGTYPE as i32))
        {
            if (((*building).Adjacent) > (1)) {
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            TypedPtrList_BuildingClass_::Count(
                                &raw const (*Buildings_59_get_mut()),
                            )
                        }))
                    {
                        'for_body: {
                            let mut obj: *mut BuildingClass = (unsafe {
                                TypedPtrList_BuildingClass_::Ptr(
                                    &raw const (*Buildings_59_get_mut()),
                                    index,
                                )
                            });
                            if (((!((obj).is_null())) && (!((*obj).IsInLimbo)))
                                && (((*(*(*obj).House).Class).House as i32) == (house as i32)))
                                && ((*(*obj).Class).IsBase)
                            {
                                let mut centdist: i32 = (unsafe {
                                    Distance_52(
                                        (unsafe { ObjectClass::Center_Coord(&raw const (*(obj as *const ObjectClass))) }),
                                        (unsafe { Cell_Coord_34(cell) }),
                                    )
                                });
                                centdist /= 256;
                                centdist -= (((unsafe {
                                    TechnoTypeClass::Width(&raw const (*(*obj).Class))
                                }) + (unsafe {
                                    TechnoTypeClass::Height(&raw const (*(*obj).Class))
                                })) / (2));
                                if ((centdist) <= ((*building).Adjacent)) {
                                    retval = (true as i32);
                                    break 'loop_;
                                }
                            }
                        }
                        index.postfix_inc();
                    }
                }
            }
        }
        return (retval != 0);
    }
pub unsafe fn Set_Cursor_Pos(this: *mut Self, mut pos: i16) -> i16 {
        let mut prevpos: i16 = 0_i16;
        if ((pos as i32) == (-1_i32)) {
            pos = (unsafe {
                DisplayClass::Click_Cell_Calc(
                    (this).cast_const(),
                    (unsafe { Get_Mouse_X_163() }),
                    (unsafe { Get_Mouse_Y_164() }),
                )
            });
        }
        if ((*this).CursorSize).is_null() {
            prevpos = (*this).ZoneCell;
            (*this).ZoneCell = pos;
            return (prevpos);
        }
        let mut w: i32 = 0_i32;
        let mut h: i32 = 0_i32;
        (unsafe {
            let _list: *const i16 = (*this).CursorSize;
            DisplayClass::Get_Occupy_Dimensions((this).cast_const(), &mut w, &mut h, _list)
        });
        let mut x: i32 =
            (unsafe { Cell_X_27((((pos as i32) + ((*this).ZoneOffset as i32)) as i16)) });
        let mut y: i32 =
            (unsafe { Cell_Y_28((((pos as i32) + ((*this).ZoneOffset as i32)) as i16)) });
        if ((x) < (unsafe { Coord_XCell_38((*this).TacticalCoord) })) {
            x = (unsafe { Coord_XCell_38((*this).TacticalCoord) });
        }
        if ((y) < (unsafe { Coord_YCell_39((*this).TacticalCoord) })) {
            y = (unsafe { Coord_YCell_39((*this).TacticalCoord) });
        }
        if (((x) + (w))
            >= ((unsafe { Coord_XCell_38((*this).TacticalCoord) })
                + (unsafe { Lepton_To_Cell_43((*this).TacLeptonWidth) })))
        {
            x = (((unsafe { Coord_XCell_38((*this).TacticalCoord) })
                + (unsafe { Lepton_To_Cell_43((*this).TacLeptonWidth) }))
                - (w));
        }
        if (((y) + (h))
            >= ((unsafe { Coord_YCell_39((*this).TacticalCoord) })
                + (unsafe { Lepton_To_Cell_43((*this).TacLeptonHeight) })))
        {
            y = (((unsafe { Coord_YCell_39((*this).TacticalCoord) })
                + (unsafe { Lepton_To_Cell_43((*this).TacLeptonHeight) }))
                - (h));
        }
        pos = ((((unsafe { XY_Cell_29(x, y) }) as i32) - ((*this).ZoneOffset as i32)) as i16);
        if ((pos as i32) == ((*this).ZoneCell as i32)) {
            return (pos);
        }
        prevpos = (*this).ZoneCell;
        if !(((*this).CursorSize).is_null()) {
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
            let _house: HousesType = (*this).PendingHouse;
            let _list: *const i16 = (*this).CursorSize;
            let _trycell: i16 = ((((*this).ZoneCell as i32) + ((*this).ZoneOffset as i32)) as i16);
            DisplayClass::Passes_Proximity_Check(
                (this).cast_const(),
                _object,
                _house,
                _list,
                _trycell,
            )
        });
        return (prevpos);
    }
pub unsafe fn Get_Occupy_Dimensions(
        this: *const Self,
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
            (*h) = (if ((1) < (((max_y) - (min_y)) + (1))) {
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
        if (!((*this).PendingObjectPtr).is_null()) && ((*(*this).PendingObjectPtr).IsActive) {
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
            && (((((unsafe { Get_Mouse_X_163() }) < ((*this).TacPixelX))
                || ((unsafe { Get_Mouse_Y_164() }) < ((*this).TacPixelY)))
                || ((unsafe { Get_Mouse_X_163() })
                    >= (((*this).TacPixelX)
                        + (unsafe { Lepton_To_Pixel_44((*this).TacLeptonWidth) }))))
                || ((unsafe { Get_Mouse_Y_164() })
                    >= (((*this).TacPixelY)
                        + (unsafe { Lepton_To_Pixel_44((*this).TacLeptonHeight) }))))
        {
            (unsafe {
                DisplayClass::Mouse_Left_Release(
                    this,
                    (-1_i32 as i16),
                    (unsafe { Get_Mouse_X_163() }),
                    (unsafe { Get_Mouse_Y_164() }),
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
                    &raw mut (*Layer_104_get_mut())
                        [(layer) as usize],
                    object,
                    _sort,
                )
            });
        }
    }
pub unsafe fn Remove(this: *mut Self, mut object: *const ObjectClass, mut layer: LayerType) {
        ();
        ();
        if !(object).is_null() {
            (unsafe {
                LayerClass::Delete(
                    &raw mut (*Layer_104_get_mut())
                        [(layer) as usize],
                    (object as *mut ObjectClass),
                )
            });
        }
    }
pub unsafe fn Click_Cell_Calc(this: *const Self, mut x: i32, mut y: i32) -> i16 {
        x -= (*this).TacPixelX;
        x = ((unsafe { Pixel_To_Lepton_45(x) }) as i32);
        y -= (*this).TacPixelY;
        y = ((unsafe { Pixel_To_Lepton_45(y) }) as i32);
        if (*IgnoreViewConstraints_123_get_mut())
            || (((x as u32) < ((*this).TacLeptonWidth as u32))
                && ((y as u32) < ((*this).TacLeptonHeight as u32)))
        {
            let mut tcoord: u32 = (unsafe {
                let _x: u16 = (unsafe {
                    Pixel_To_Lepton_45(
                        (unsafe {
                            Lepton_To_Pixel_44((unsafe { Coord_X_31((*this).TacticalCoord) }))
                        }),
                    )
                });
                let _y: u16 = (unsafe {
                    Pixel_To_Lepton_45(
                        (unsafe {
                            Lepton_To_Pixel_44((unsafe { Coord_Y_32((*this).TacticalCoord) }))
                        }),
                    )
                });
                XY_Coord_30(_x, _y)
            });
            return (unsafe {
                Coord_Cell_33(
                    (unsafe {
                        Coord_Add_35(tcoord, (unsafe { XY_Coord_30((x as u16), (y as u16)) }))
                    }),
                )
            });
        }
        return ((-1_i32) as i16);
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
        let mut crude: FacingType = (unsafe { Dir_Facing_47(facing) });
        if (((unsafe { Coord_X_31((*this).TacticalCoord) }) as i32)
            == ((unsafe { Cell_To_Lepton_42((*this).MapCellX) }) as i32))
            && ((crude as i32) != (FacingType_FACING_W as i32))
        {
            if ((crude as i32) == (FacingType_FACING_SW as i32)) {
                facing = DirType_DIR_S;
            }
            if ((crude as i32) == (FacingType_FACING_NW as i32)) {
                facing = DirType_DIR_N;
            }
        }
        if (((unsafe { Coord_Y_32((*this).TacticalCoord) }) as i32)
            == ((unsafe { Cell_To_Lepton_42((*this).MapCellY) }) as i32))
            && ((crude as i32) != (FacingType_FACING_N as i32))
        {
            if ((crude as i32) == (FacingType_FACING_NW as i32)) {
                facing = DirType_DIR_W;
            }
            if ((crude as i32) == (FacingType_FACING_NE as i32)) {
                facing = DirType_DIR_E;
            }
        }
        if ((((unsafe { Coord_X_31((*this).TacticalCoord) }) as i32)
            + ((*this).TacLeptonWidth as i32))
            == ((unsafe { Cell_To_Lepton_42((((*this).MapCellX) + ((*this).MapCellWidth))) })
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
        if ((((unsafe { Coord_Y_32((*this).TacticalCoord) }) as i32)
            + ((*this).TacLeptonHeight as i32))
            == ((unsafe { Cell_To_Lepton_42((((*this).MapCellY) + ((*this).MapCellHeight))) })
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
            (unsafe { Coord_Move_161((*this).TacticalCoord, facing, ((*distance) as u16)) });
        let mut xx: i32 = ((((unsafe { Coord_X_31(coord) }) as i16) as i32)
            - (((unsafe { Cell_To_Lepton_42((*this).MapCellX) }) as i16) as i32));
        let mut yy: i32 = ((((unsafe { Coord_Y_32(coord) }) as i16) as i32)
            - (((unsafe { Cell_To_Lepton_42((*this).MapCellY) }) as i16) as i32));
        let mut shifted: bool = ((unsafe {
            let _w: i32 = ((*this).TacLeptonWidth as i32);
            let _h: i32 = ((*this).TacLeptonHeight as i32);
            let _width: i32 = ((unsafe { Cell_To_Lepton_42((*this).MapCellWidth) }) as i32);
            let _height: i32 = ((unsafe { Cell_To_Lepton_42((*this).MapCellHeight) }) as i32);
            Confine_Rect_156(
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
                (((xx) + ((unsafe { Cell_To_Lepton_42((*this).MapCellX) }) as i32)) as u16);
            let _y: u16 =
                (((yy) + ((unsafe { Cell_To_Lepton_42((*this).MapCellY) }) as i32)) as u16);
            XY_Coord_30(_x, _y)
        });
        if shifted {
            (*distance) = (unsafe { Distance_52((*this).TacticalCoord, coord) });
        }
        if (!((*distance) != 0)) || ((coord) == ((*this).TacticalCoord)) {
            return (false);
        }
        if really {
            (unsafe { DisplayClass::Set_Tactical_Position(this, coord) });
            (*this).IsToRedraw = (true as u32);
            (unsafe { MapClass::Flag_To_Redraw(this as *mut MapClass, false) });
            let mut index: i32 = 0_i32;
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    LayerClass::Count(
                        &raw const (*Layer_104_get_mut())
                            [(LayerType_LAYER_TOP) as usize],
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        ObjectClass::Mark(
                            &raw mut (*(unsafe {
                                LayerClass::operator_index(
                                    &raw const (*Layer_104_get_mut())[(LayerType_LAYER_TOP) as usize],
                                    index,
                                )
                            })),
                            MarkType_MARK_CHANGE,
                        )
                    });
                }
                index.postfix_inc();
            }
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    LayerClass::Count(
                        &raw const (*Layer_104_get_mut())
                            [(LayerType_LAYER_AIR) as usize],
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        ObjectClass::Mark(
                            &raw mut (*(unsafe {
                                LayerClass::operator_index(
                                    &raw const (*Layer_104_get_mut())[(LayerType_LAYER_AIR) as usize],
                                    index,
                                )
                            })),
                            MarkType_MARK_CHANGE,
                        )
                    });
                }
                index.postfix_inc();
            }
        }
        return (true);
    }
pub unsafe fn Refresh_Cells(this: *mut Self, mut cell: i16, mut list: *const i16) {
        let mut tlist: [i16; 36] = [0_i16; 36];
        if (((*list) as i32) == (32766)) {
            list.postfix_inc();
        }
        (unsafe {
            let _len: i32 = (((::std::mem::size_of::<[i16; 36]>() as usize)
                .wrapping_div((::std::mem::size_of::<i16>() as usize)))
                as i32);
            let _dest: *mut i16 = tlist.as_mut_ptr();
            List_Copy_53(list, _len, _dest)
        });
        let mut tt: *mut i16 = tlist.as_mut_ptr();
        let mut count: i32 = 0;
        'loop_: while (((*tt) as i32) != (32767)) {
            if ((count as usize)
                >= ((::std::mem::size_of::<[i16; 36]>() as usize)
                    .wrapping_div((::std::mem::size_of::<i16>() as usize))))
            {
                break;
            }
            let mut newcell: i16 = (((cell as i32) + ((*tt.postfix_inc()) as i32)) as i16);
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
            count.postfix_inc();
        }
    }
pub unsafe fn Cell_Shadow(this: *const Self, mut cell: i16, mut house: *mut HouseClass) -> i32 {
        let mut index: i32 = 0;
        let mut value: i32 = -1_i32;
        if ((((unsafe { Cell_X_27(cell) }) - (1)) as u32) >= (((128) - (2)) as u32)) {
            return (-1_i32);
        }
        if ((((unsafe { Cell_Y_28(cell) }) - (1)) as u32) >= (((128) - (2)) as u32)) {
            return (-1_i32);
        }
        let mut cellptr: *const CellClass =
            (&(*(unsafe { MapClass::operator_index_28(&raw const (*(this as *const MapClass)), cell) }))
                as *const CellClass);
        if (!(unsafe { CellClass::Is_Visible(&raw const (*cellptr), house) }))
            && (!(unsafe { CellClass::Is_Mapped(&raw const (*cellptr), house) }))
        {
            value = -2_i32;
        }
        if (unsafe { CellClass::Is_Mapped(&raw const (*cellptr), house) }) {
            cell = ((cell as i32) - ((128) + (1))) as i16;
            cellptr = (cellptr).wrapping_sub((((128) + (1)) as i32) as usize);
            if (!(unsafe { CellClass::Is_Mapped(&raw const (*cellptr), house) }))
                && (unsafe { MapClass::In_Radar(this as *mut MapClass, cell) })
            {
                index |= 64;
            }
            cell.postfix_inc();
            cellptr.postfix_inc();
            if (!(unsafe { CellClass::Is_Mapped(&raw const (*cellptr), house) }))
                && (unsafe { MapClass::In_Radar(this as *mut MapClass, cell) })
            {
                index |= 128;
            }
            cell.postfix_inc();
            cellptr.postfix_inc();
            if (!(unsafe { CellClass::Is_Mapped(&raw const (*cellptr), house) }))
                && (unsafe { MapClass::In_Radar(this as *mut MapClass, cell) })
            {
                index |= 1;
            }
            cell = ((cell as i32) + ((128) - (2))) as i16;
            cellptr = (cellptr).wrapping_add((((128) - (2)) as i32) as usize);
            if (!(unsafe { CellClass::Is_Mapped(&raw const (*cellptr), house) }))
                && (unsafe { MapClass::In_Radar(this as *mut MapClass, cell) })
            {
                index |= 32;
            }
            cell = ((cell as i32) + 2) as i16;
            cellptr = (cellptr).wrapping_add((2 as i32) as usize);
            if (!(unsafe { CellClass::Is_Mapped(&raw const (*cellptr), house) }))
                && (unsafe { MapClass::In_Radar(this as *mut MapClass, cell) })
            {
                index |= 2;
            }
            cell = ((cell as i32) + ((128) - (2))) as i16;
            cellptr = (cellptr).wrapping_add((((128) - (2)) as i32) as usize);
            if (!(unsafe { CellClass::Is_Mapped(&raw const (*cellptr), house) }))
                && (unsafe { MapClass::In_Radar(this as *mut MapClass, cell) })
            {
                index |= 16;
            }
            cell.postfix_inc();
            cellptr.postfix_inc();
            if (!(unsafe { CellClass::Is_Mapped(&raw const (*cellptr), house) }))
                && (unsafe { MapClass::In_Radar(this as *mut MapClass, cell) })
            {
                index |= 8;
            }
            cell.postfix_inc();
            cellptr.postfix_inc();
            if (!(unsafe { CellClass::Is_Mapped(&raw const (*cellptr), house) }))
                && (unsafe { MapClass::In_Radar(this as *mut MapClass, cell) })
            {
                index |= 4;
            }
            value = ((*_shadow_236_get_mut())[(index) as usize]
                as i32);
        }
        return (value);
    }
pub unsafe fn Map_Cell(
        this: *mut Self,
        mut cell: i16,
        mut house: *mut HouseClass,
        mut check_radar_spied: bool,
        mut and_for_allies: bool,
    ) -> bool {
        if ((house).is_null()) || (!(unsafe { MapClass::In_Radar(this as *mut MapClass, cell) })) {
            return (false);
        }
        if !((*house).IsHuman) {
            if (!(*ShareAllyVisibility_87_get_mut()))
                || ((!(and_for_allies)) && (!(check_radar_spied)))
            {
                return false;
            }
        }
        if (((*Session_91_get_mut()).Type as i32)
            != (GameType_GAME_GLYPHX_MULTIPLAYER as i32))
        {
            if (!(house).is_null())
                && ((house) != (*PlayerPtr_56_get_mut()))
            {
                if ((((*house).RadarSpied)
                    & (((1)
                        << (((*(*(*PlayerPtr_56_get_mut()))
                            .Class)
                            .House) as i32)) as u32))
                    != 0)
                {
                    house = (*PlayerPtr_56_get_mut());
                }
                if (((*Session_91_get_mut()).Type as i32)
                    == (GameType_GAME_NORMAL as i32))
                    && (unsafe {
                        HouseClass::Is_Ally_5(
                            &raw const (*(house).cast_const()),
                            (*PlayerPtr_56_get_mut()),
                        )
                    })
                {
                    house = (*PlayerPtr_56_get_mut());
                }
            }
        } else {
            if (!(house).is_null()) && (check_radar_spied) {
                {
                    let mut i: i32 = 0;
                    'loop_: while ((i)
                        < (unsafe {
                            PlayerList::Count(
                                &raw const (*Session_91_get_mut())
                                .Players,
                            )
                        }))
                    {
                        'for_body: {
                            let mut player_ptr: *mut HouseClass = (unsafe {
                                HouseClass::As_Pointer(
                                    (*(unsafe {
                                        PlayerList::operator_index(
                                            &raw const (*Session_91_get_mut())
                                            .Players,
                                            i,
                                        )
                                    }))
                                    .Player
                                    .ID,
                                )
                            });
                            if (*player_ptr).IsHuman {
                                if ((((*house).RadarSpied)
                                    & (((1) << (((*(*player_ptr).Class).House) as i32)) as u32))
                                    != 0)
                                {
                                    (unsafe {
                                        DisplayClass::Map_Cell(this, cell, player_ptr, false, false)
                                    });
                                }
                            }
                        }
                        i.postfix_inc();
                    }
                }
            }
        }
        if ((*ShareAllyVisibility_87_get_mut())
            && (and_for_allies))
            && (((*Session_91_get_mut()).Type as i32)
                == (GameType_GAME_GLYPHX_MULTIPLAYER as i32))
        {
            {
                let mut i: i32 = 0;
                'loop_: while ((i)
                    < (unsafe {
                        PlayerList::Count(
                            &raw const (*Session_91_get_mut())
                                .Players,
                        )
                    }))
                {
                    'for_body: {
                        let mut player_ptr: *mut HouseClass = (unsafe {
                            HouseClass::As_Pointer(
                                (*(unsafe {
                                    PlayerList::operator_index(
                                        &raw const (*Session_91_get_mut())
                                        .Players,
                                        i,
                                    )
                                }))
                                .Player
                                .ID,
                            )
                        });
                        if ((!(player_ptr).is_null()) && ((*player_ptr).IsActive))
                            && ((*player_ptr).IsHuman)
                        {
                            if ((player_ptr) != (house))
                                && (unsafe {
                                    HouseClass::Is_Ally_5(
                                        &raw const (*(house).cast_const()),
                                        player_ptr,
                                    )
                                })
                            {
                                (unsafe {
                                    DisplayClass::Map_Cell(
                                        this,
                                        cell,
                                        player_ptr,
                                        check_radar_spied,
                                        false,
                                    )
                                });
                            }
                        }
                    }
                    i.postfix_inc();
                }
            }
        }
        let mut cellptr: *mut CellClass =
            (&mut (*(unsafe { MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), cell) }))
                as *mut CellClass);
        if (unsafe { CellClass::Is_Mapped(&raw const (*(cellptr).cast_const()), house) }) {
            if !(unsafe { CellClass::Is_Visible(&raw const (*(cellptr).cast_const()), house) }) {
                (unsafe { CellClass::Redraw_Objects(&raw mut (*cellptr), false) });
            }
            return (false);
        }
        (unsafe { CellClass::Set_Mapped(&raw mut (*cellptr), house, true) });
        (unsafe { CellClass::Redraw_Objects(&raw mut (*cellptr), false) });
        if ((unsafe { DisplayClass::Cell_Shadow((this).cast_const(), cell, house) }) == (-1_i32)) {
            (unsafe { CellClass::Set_Visible(&raw mut (*cellptr), house, true) });
        }
        let mut xx: i32 = (unsafe { Cell_X_27(cell) });
        {
            let mut dir: FacingType = FacingType_FACING_FIRST;
            'loop_: while ((dir as i32) < (FacingType_FACING_COUNT as i32)) {
                'for_body: {
                    let mut shadow: i32 = 0_i32;
                    let mut c: i16 = 0_i16;
                    let mut xdiff: i32 = 0_i32;
                    c = (unsafe { Adjacent_Cell_49(cell, dir) });
                    if ((c as u32) >= (((128) * (128)) as u32)) {
                        break 'for_body;
                    }
                    xdiff = ((unsafe { Cell_X_27(c) }) - (xx));
                    xdiff = (if ((xdiff) < (0)) { -(xdiff) } else { (xdiff) });
                    if ((xdiff) > (1)) {
                        break 'for_body;
                    }
                    let mut cptr: *mut CellClass =
                        (&mut (*(unsafe { MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), c) }))
                            as *mut CellClass);
                    (unsafe { CellClass::Redraw_Objects(&raw mut (*cptr), false) });
                    if ((c as i32) != (cell as i32))
                        && (!(unsafe {
                            CellClass::Is_Visible(&raw const (*(cptr).cast_const()), house)
                        }))
                    {
                        shadow =
                            (unsafe { DisplayClass::Cell_Shadow((this).cast_const(), c, house) });
                        if ((shadow) == (-1_i32)) {
                            if !(unsafe {
                                CellClass::Is_Mapped(&raw const (*(cptr).cast_const()), house)
                            }) {
                                (unsafe {
                                    DisplayClass::Map_Cell(this, c, house, check_radar_spied, false)
                                });
                            } else {
                                (unsafe { CellClass::Set_Visible(&raw mut (*cptr), house, true) });
                            }
                        } else {
                            if ((shadow) != (-2_i32))
                                && (!(unsafe {
                                    CellClass::Is_Mapped(&raw const (*(cptr).cast_const()), house)
                                }))
                            {
                                (unsafe {
                                    DisplayClass::Map_Cell(this, c, house, check_radar_spied, false)
                                });
                            }
                        }
                    }
                }
                (unsafe {
                    let _n: *mut FacingType = &mut dir;
                    operator_post_inc_7(_n, 0)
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
        this: *const Self,
        mut coord: u32,
        mut x: *mut i32,
        mut y: *mut i32,
    ) -> bool {
        let mut xtac: i32 = ((unsafe {
            Pixel_To_Lepton_45(
                (unsafe { Lepton_To_Pixel_44((unsafe { Coord_X_31((*this).TacticalCoord) })) }),
            )
        }) as i32);
        let mut xoff: i32 = ((unsafe {
            Pixel_To_Lepton_45((unsafe { Lepton_To_Pixel_44((unsafe { Coord_X_31(coord) })) }))
        }) as i32);
        xoff = (((xoff) + ((256) * (2))) - (xtac));
        let mut ytac: i32 = ((unsafe {
            Pixel_To_Lepton_45(
                (unsafe { Lepton_To_Pixel_44((unsafe { Coord_Y_32((*this).TacticalCoord) })) }),
            )
        }) as i32);
        let mut yoff: i32 = ((unsafe {
            Pixel_To_Lepton_45((unsafe { Lepton_To_Pixel_44((unsafe { Coord_Y_32(coord) })) }))
        }) as i32);
        yoff = (((yoff) + ((256) * (2))) - (ytac));
        (*x) = ((unsafe { Lepton_To_Pixel_44((xoff as u16)) }) - ((24) * (2)));
        (*y) = ((unsafe { Lepton_To_Pixel_44((yoff as u16)) }) - ((24) * (2)));
        return ((coord != 0)
            && ((*IgnoreViewConstraints_123_get_mut())
                || (((xoff) <= (((*this).TacLeptonWidth as i32) + (((256) * (2)) * (2))))
                    && ((yoff) <= (((*this).TacLeptonHeight as i32) + (((256) * (2)) * (2)))))));
    }
pub unsafe fn Push_Onto_TacMap(this: *mut Self, source: *mut u32, dest: *mut u32) -> bool {
        if (!((*source) != 0)) || (!((*dest) != 0)) {
            return (false);
        }
        let mut x1: i32 = ((unsafe { Coord_X_31((*source)) }) as i32);
        let mut y1: i32 = ((unsafe { Coord_Y_32((*source)) }) as i32);
        let mut x2: i32 = ((unsafe { Coord_X_31((*dest)) }) as i32);
        let mut y2: i32 = ((unsafe { Coord_Y_32((*dest)) }) as i32);
        let mut left: i32 = ((unsafe { Coord_X_31((*this).TacticalCoord) }) as i32);
        let mut right: i32 = (((unsafe { Coord_X_31((*this).TacticalCoord) }) as i32)
            + ((*this).TacLeptonWidth as i32));
        let mut top: i32 = ((unsafe { Coord_Y_32((*this).TacticalCoord) }) as i32);
        let mut bottom: i32 = (((unsafe { Coord_Y_32((*this).TacticalCoord) }) as i32)
            + ((*this).TacLeptonHeight as i32));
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
        x1 = (unsafe { Bound_222(x1, left, right) });
        x2 = (unsafe { Bound_222(x2, left, right) });
        y1 = (unsafe { Bound_222(y1, top, bottom) });
        y2 = (unsafe { Bound_222(y2, top, bottom) });
        (*source) = (unsafe { XY_Coord_30((x1 as u16), (y1 as u16)) });
        (*dest) = (unsafe { XY_Coord_30((x2 as u16), (y2 as u16)) });
        return (true);
    }
pub unsafe fn Cell_Object(
        this: *const Self,
        mut cell: i16,
        mut x: i32,
        mut y: i32,
    ) -> *mut ObjectClass {
        return (unsafe {
            CellClass::Cell_Object(
                &raw const (*(unsafe { MapClass::operator_index_28(&raw const (*(this as *const MapClass)), cell) })),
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
            (unsafe { BStart_167(BenchType_BENCH_TACTICAL) });
            (*this).IsToRedraw = (false as u32);
            (unsafe { DisplayClass::Refresh_Band(this) });
            (unsafe {
                ChronalVortexClass::Set_Redraw(
                    &raw mut (*ChronalVortex_95_get_mut()),
                )
            });
            let mut num: i32 = (unsafe {
                MessageListClass::Num_Messages(
                    &raw const (*Session_91_get_mut())
                        .Messages,
                )
            });
            if ((num) > (0)) {
                let mut cell: i16 = 0_i16;
                cell = (unsafe { Coord_Cell_33((*this).TacticalCoord) });
                'loop_: while ((cell as i32)
                    < ((((unsafe { Coord_Cell_33((*this).TacticalCoord) }) as i32)
                        + (unsafe { Lepton_To_Cell_43((*this).TacLeptonWidth) }))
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
                    ((((unsafe { Coord_Cell_33((*this).TacticalCoord) }) as i32) + (128)) as i16);
                'loop_: while ((cell as i32)
                    < (((((unsafe { Coord_Cell_33((*this).TacticalCoord) }) as i32) + (128))
                        + (unsafe { Lepton_To_Cell_43((*this).TacLeptonWidth) }))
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
                    cell = ((((unsafe { Coord_Cell_33((*this).TacticalCoord) }) as i32)
                        + ((128) * (2))) as i16);
                    'loop_: while ((cell as i32)
                        < (((((unsafe { Coord_Cell_33((*this).TacticalCoord) }) as i32)
                            + ((128) * (2)))
                            + (unsafe { Lepton_To_Cell_43((*this).TacLeptonWidth) }))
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
                if ((num) > (2)) {
                    cell = ((((unsafe { Coord_Cell_33((*this).TacticalCoord) }) as i32)
                        + ((128) * (3))) as i16);
                    'loop_: while ((cell as i32)
                        < (((((unsafe { Coord_Cell_33((*this).TacticalCoord) }) as i32)
                            + ((128) * (3)))
                            + (unsafe { Lepton_To_Cell_43((*this).TacLeptonWidth) }))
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
                    cell = ((((unsafe { Coord_Cell_33((*this).TacticalCoord) }) as i32)
                        + ((128) * (4))) as i16);
                    'loop_: while ((cell as i32)
                        < (((((unsafe { Coord_Cell_33((*this).TacticalCoord) }) as i32)
                            + ((128) * (4)))
                            + (unsafe { Lepton_To_Cell_43((*this).TacLeptonWidth) }))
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
                Lepton_To_Pixel_44((unsafe { Coord_X_31((*this).DesiredTacticalCoord) }))
            }) != (unsafe {
                Lepton_To_Pixel_44((unsafe { Coord_X_31((*this).TacticalCoord) }))
            })) || ((unsafe {
                Lepton_To_Pixel_44((unsafe { Coord_Y_32((*this).DesiredTacticalCoord) }))
            }) != (unsafe {
                Lepton_To_Pixel_44((unsafe { Coord_Y_32((*this).TacticalCoord) }))
            })) {
                let mut xmod: i32 = (unsafe {
                    Lepton_To_Pixel_44((unsafe { Coord_X_31((*this).DesiredTacticalCoord) }))
                });
                let mut ymod: i32 = (unsafe {
                    Lepton_To_Pixel_44((unsafe { Coord_Y_32((*this).DesiredTacticalCoord) }))
                });
                let mut oldx: i32 = ((unsafe {
                    Lepton_To_Pixel_44((unsafe { Coord_X_31((*this).TacticalCoord) }))
                }) - (xmod));
                let mut oldy: i32 = ((unsafe {
                    Lepton_To_Pixel_44((unsafe { Coord_Y_32((*this).TacticalCoord) }))
                }) - (ymod));
                let mut oldw: i32 = ((unsafe { Lepton_To_Pixel_44((*this).TacLeptonWidth) })
                    - (if ((oldx) < (0)) { -(oldx) } else { (oldx) }));
                let mut oldh: i32 = ((unsafe { Lepton_To_Pixel_44((*this).TacLeptonHeight) })
                    - (if ((oldy) < (0)) { -(oldy) } else { (oldy) }));
                if ((oldw) < (1)) {
                    forced = true;
                }
                if ((oldh) < (1)) {
                    forced = true;
                }
                let mut redraw_right: i32 = (if ((oldx) < (0)) { true } else { false } as i32);
                let mut redraw_left: i32 = (if ((oldx) > (0)) { true } else { false } as i32);
                let mut redraw_bottom: i32 = (if ((oldy) < (0)) { true } else { false } as i32);
                let mut redraw_top: i32 = (if ((oldy) > (0)) { true } else { false } as i32);
                if (!(forced))
                    && (((oldw) != (unsafe { Lepton_To_Pixel_44((*this).TacLeptonWidth) }))
                        || ((oldh) != (unsafe { Lepton_To_Pixel_44((*this).TacLeptonHeight) })))
                {
                    (unsafe { DisplayClass::Set_Cursor_Pos(this, (-1_i32 as i16)) });
                    if (unsafe {
                        GraphicBufferClass::Get_IsDirectDraw(
                            &raw const (*HidPage_69_get_mut()),
                        )
                    }) {
                        (unsafe { Hide_Mouse_165() });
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
                                &raw mut (*SeenBuff_68_get_mut()),
                                &mut (*HidPage_69_get_mut()),
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                oldw,
                                oldh,
                            )
                        });
                        (unsafe { Show_Mouse_166() });
                    } else {
                        (unsafe {
                            let _source: *mut GraphicBufferClass =
                                &mut (*HidPage_69_get_mut());
                            let _sx: i32 =
                                ((if ((oldx) < (0)) { -oldx } else { 0 }) + ((*this).TacPixelX));
                            let _sy: i32 =
                                ((if ((oldy) < (0)) { -oldy } else { 0 }) + ((*this).TacPixelY));
                            let _dx: i32 =
                                ((if ((oldx) < (0)) { 0 } else { oldx }) + ((*this).TacPixelX));
                            let _dy: i32 =
                                ((if ((oldy) < (0)) { 0 } else { oldy }) + ((*this).TacPixelY));
                            GraphicBufferClass::Blit_7(
                                &raw mut (*HidPage_69_get_mut()),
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
                (*ScenarioInit_86_get_mut()).postfix_inc();
                (unsafe {
                    let _coord: u32 = (*this).DesiredTacticalCoord;
                    DisplayClass::Set_Tactical_Position(this, _coord)
                });
                (*ScenarioInit_86_get_mut()).postfix_dec();
                if !(forced) {
                    let mut startx: i32 = -(unsafe {
                        Lepton_To_Pixel_44(
                            ((unsafe { Coord_XLepton_40((*this).TacticalCoord) }) as u16),
                        )
                    });
                    let mut starty: i32 = -(unsafe {
                        Lepton_To_Pixel_44(
                            ((unsafe { Coord_YLepton_41((*this).TacticalCoord) }) as u16),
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
                                    'loop__8: while ((x)
                                        <= ((unsafe {
                                            Lepton_To_Pixel_44((*this).TacLeptonWidth)
                                        }) + ((24) * (2))))
                                    {
                                        'for_body_6: {
                                            let mut c: i16 = (unsafe {
                                                let _x: i32 = ((unsafe {
                                                    Bound_222(
                                                        x,
                                                        0,
                                                        ((unsafe {
                                                            Lepton_To_Pixel_44(
                                                                (*this).TacLeptonWidth,
                                                            )
                                                        }) - (1)),
                                                    )
                                                }) + ((*this).TacPixelX));
                                                let _y: i32 = ((unsafe {
                                                    Bound_222(
                                                        y,
                                                        0,
                                                        ((unsafe {
                                                            Lepton_To_Pixel_44(
                                                                (*this).TacLeptonHeight,
                                                            )
                                                        }) - (1)),
                                                    )
                                                }) + ((*this).TacPixelY));
                                                DisplayClass::Click_Cell_Calc(
                                                    (this).cast_const(),
                                                    _x,
                                                    _y,
                                                )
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
                            y = ((unsafe { Lepton_To_Pixel_44((*this).TacLeptonHeight) })
                                - ((24) * ((1) + (extra_y))));
                            'loop_: while ((y)
                                <= ((unsafe { Lepton_To_Pixel_44((*this).TacLeptonHeight) })
                                    + ((24) * (3))))
                            {
                                'for_body: {
                                    x = startx;
                                    'loop__9: while ((x)
                                        <= ((unsafe {
                                            Lepton_To_Pixel_44((*this).TacLeptonWidth)
                                        }) + ((24) * (2))))
                                    {
                                        'for_body_7: {
                                            let mut c: i16 = (unsafe {
                                                let _x: i32 = ((unsafe {
                                                    Bound_222(
                                                        x,
                                                        0,
                                                        ((unsafe {
                                                            Lepton_To_Pixel_44(
                                                                (*this).TacLeptonWidth,
                                                            )
                                                        }) - (1)),
                                                    )
                                                }) + ((*this).TacPixelX));
                                                let _y: i32 = ((unsafe {
                                                    Bound_222(
                                                        y,
                                                        0,
                                                        ((unsafe {
                                                            Lepton_To_Pixel_44(
                                                                (*this).TacLeptonHeight,
                                                            )
                                                        }) - (1)),
                                                    )
                                                }) + ((*this).TacPixelY));
                                                DisplayClass::Click_Cell_Calc(
                                                    (this).cast_const(),
                                                    _x,
                                                    _y,
                                                )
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
                                    'loop__10: while ((y)
                                        <= ((unsafe {
                                            Lepton_To_Pixel_44((*this).TacLeptonHeight)
                                        }) + ((24) * (2))))
                                    {
                                        'for_body_8: {
                                            let mut c: i16 = (unsafe {
                                                let _x: i32 = ((unsafe {
                                                    Bound_222(
                                                        x,
                                                        0,
                                                        ((unsafe {
                                                            Lepton_To_Pixel_44(
                                                                (*this).TacLeptonWidth,
                                                            )
                                                        }) - (1)),
                                                    )
                                                }) + ((*this).TacPixelX));
                                                let _y: i32 = ((unsafe {
                                                    Bound_222(
                                                        y,
                                                        0,
                                                        ((unsafe {
                                                            Lepton_To_Pixel_44(
                                                                (*this).TacLeptonHeight,
                                                            )
                                                        }) - (1)),
                                                    )
                                                }) + ((*this).TacPixelY));
                                                DisplayClass::Click_Cell_Calc(
                                                    (this).cast_const(),
                                                    _x,
                                                    _y,
                                                )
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
                            x = ((unsafe { Lepton_To_Pixel_44((*this).TacLeptonWidth) })
                                - ((24) * ((extra_x) + (1))));
                            'loop_: while ((x)
                                <= ((unsafe { Lepton_To_Pixel_44((*this).TacLeptonWidth) })
                                    + ((24) * (3))))
                            {
                                'for_body: {
                                    y = starty;
                                    'loop__11: while ((y)
                                        <= ((unsafe {
                                            Lepton_To_Pixel_44((*this).TacLeptonHeight)
                                        }) + ((24) * (2))))
                                    {
                                        'for_body_9: {
                                            let mut c: i16 = (unsafe {
                                                let _x: i32 = ((unsafe {
                                                    Bound_222(
                                                        x,
                                                        0,
                                                        ((unsafe {
                                                            Lepton_To_Pixel_44(
                                                                (*this).TacLeptonWidth,
                                                            )
                                                        }) - (1)),
                                                    )
                                                }) + ((*this).TacPixelX));
                                                let _y: i32 = ((unsafe {
                                                    Bound_222(
                                                        y,
                                                        0,
                                                        ((unsafe {
                                                            Lepton_To_Pixel_44(
                                                                (*this).TacLeptonHeight,
                                                            )
                                                        }) - (1)),
                                                    )
                                                }) + ((*this).TacPixelY));
                                                DisplayClass::Click_Cell_Calc(
                                                    (this).cast_const(),
                                                    _x,
                                                    _y,
                                                )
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
                            Lepton_To_Pixel_44(
                                ((unsafe { Coord_XLepton_40((*this).TacticalCoord) }) as u16),
                            )
                        });
                        let mut starty: i32 = -(unsafe {
                            Lepton_To_Pixel_44(
                                ((unsafe { Coord_YLepton_41((*this).TacticalCoord) }) as u16),
                            )
                        });
                        oldw -= 24;
                        oldh -= 24;
                        y = starty;
                        'loop_: while ((y)
                            <= ((unsafe { Lepton_To_Pixel_44((*this).TacLeptonHeight) })
                                + ((24) * (2))))
                        {
                            'for_body: {
                                x = startx;
                                'loop__12: while ((x)
                                    <= ((unsafe { Lepton_To_Pixel_44((*this).TacLeptonWidth) })
                                        + ((24) * (2))))
                                {
                                    'for_body_10: {
                                        if ((((x) <= (oldx)) || ((x) >= ((oldx) + (oldw))))
                                            || ((y) <= (oldy)))
                                            || ((y) >= ((oldy) + (oldh)))
                                        {
                                            let mut c: i16 = (unsafe {
                                                let _x: i32 = ((unsafe {
                                                    Bound_222(
                                                        x,
                                                        0,
                                                        ((unsafe {
                                                            Lepton_To_Pixel_44(
                                                                (*this).TacLeptonWidth,
                                                            )
                                                        }) - (1)),
                                                    )
                                                }) + ((*this).TacPixelX));
                                                let _y: i32 = ((unsafe {
                                                    Bound_222(
                                                        y,
                                                        0,
                                                        ((unsafe {
                                                            Lepton_To_Pixel_44(
                                                                (*this).TacLeptonHeight,
                                                            )
                                                        }) - (1)),
                                                    )
                                                }) + ((*this).TacPixelY));
                                                DisplayClass::Click_Cell_Calc(
                                                    (this).cast_const(),
                                                    _x,
                                                    _y,
                                                )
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
                (*ScenarioInit_86_get_mut()).postfix_inc();
                if (((*this).DesiredTacticalCoord) != ((*this).TacticalCoord)) {
                    (unsafe {
                        let _coord: u32 = (*this).DesiredTacticalCoord;
                        DisplayClass::Set_Tactical_Position(this, _coord)
                    });
                }
                (*ScenarioInit_86_get_mut()).postfix_dec();
            }
            if forced {
                (unsafe {
                    BooleanVectorClass::Set(
                        &raw mut (*CellRedraw_122_get_mut()),
                    )
                });
            }
            if (unsafe {
                GraphicBufferClass::Lock(
                    &raw mut (*HidPage_69_get_mut()),
                )
            }) {
                (unsafe { DisplayClass::Redraw_Icons(this) });
                (unsafe {
                    GraphicBufferClass::Unlock(
                        &raw mut (*HidPage_69_get_mut()),
                    )
                });
            }
            if (unsafe {
                GraphicBufferClass::Lock(
                    &raw mut (*HidPage_69_get_mut()),
                )
            }) {
                (unsafe {
                    ChronalVortexClass::Render(
                        &raw mut (*ChronalVortex_95_get_mut()),
                    )
                });
                (unsafe { BStart_167(BenchType_BENCH_OBJECTS) });
                {
                    let mut layer: LayerType = LayerType_LAYER_FIRST;
                    'loop_: while ((layer as i32) < (LayerType_LAYER_COUNT as i32)) {
                        'for_body: {
                            {
                                let mut index: i32 = 0;
                                'loop__13: while ((index)
                                    < (unsafe {
                                        LayerClass::Count(
                                            &raw const (*Layer_104_get_mut())[(layer) as usize],
                                        )
                                    }))
                                {
                                    'for_body_11: {
                                        let mut ptr: *mut ObjectClass = (unsafe {
                                            LayerClass::operator_index(
                                                &raw const (*Layer_104_get_mut())
                                                    [(layer) as usize],
                                                index,
                                            )
                                        });
                                        ();
                                        (unsafe { ObjectClass::Render(&raw mut (*(ptr as *mut ObjectClass)), forced) });
                                    }
                                    index.postfix_inc();
                                }
                            }
                        }
                        (unsafe {
                            let _n: *mut LayerType = &mut layer;
                            operator_post_inc_3(_n, 0)
                        });
                    }
                }
                (unsafe { BEnd_168(BenchType_BENCH_OBJECTS) });
                (unsafe { BStart_167(BenchType_BENCH_SHROUD) });
                (unsafe { DisplayClass::Redraw_Shadow(this) });
                (unsafe { BEnd_168(BenchType_BENCH_SHROUD) });
            }
            (unsafe {
                GraphicBufferClass::Unlock(
                    &raw mut (*HidPage_69_get_mut()),
                )
            });
            if ((*this).IsRubberBand != 0) {
                (unsafe {
                    let _x1: i32 = (((*this).BandX) + ((*this).TacPixelX));
                    let _y1: i32 = (((*this).BandY) + ((*this).TacPixelY));
                    let _x2: i32 = (((*this).NewX) + ((*this).TacPixelX));
                    let _y2: i32 = (((*this).NewY) + ((*this).TacPixelY));
                    GraphicBufferClass::Draw_Rect(
                        &raw mut (*(*LogicPage_71_get_mut())),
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
                    &raw mut (*CellRedraw_122_get_mut()),
                )
            });
            (unsafe { BEnd_168(BenchType_BENCH_TACTICAL) });
        }
    }
pub unsafe fn Redraw_Icons(this: *mut Self) {
        (*this).IsShadowPresent = (false as u32);
        {
            let mut y: i32 = -(unsafe { Coord_YLepton_41((*this).TacticalCoord) });
            'loop_: while ((y) <= ((*this).TacLeptonHeight as i32)) {
                'for_body: {
                    {
                        let mut x: i32 = -(unsafe { Coord_XLepton_40((*this).TacticalCoord) });
                        'loop__14: while ((x) <= ((*this).TacLeptonWidth as i32)) {
                            'for_body_12: {
                                let mut coord: u32 = (unsafe {
                                    Coord_Add_35(
                                        (*this).TacticalCoord,
                                        (unsafe { XY_Coord_30((x as u16), (y as u16)) }),
                                    )
                                });
                                let mut cell: i16 = (unsafe { Coord_Cell_33(coord) });
                                coord =
                                    (unsafe { Coord_Whole_36((unsafe { Cell_Coord_34(cell) })) });
                                if (unsafe { DisplayClass::In_View((this).cast_const(), cell) })
                                    && (unsafe {
                                        DisplayClass::Is_Cell_Flagged((this).cast_const(), cell)
                                    })
                                {
                                    let mut xpixel: i32 = 0_i32;
                                    let mut ypixel: i32 = 0_i32;
                                    if (unsafe {
                                        DisplayClass::Coord_To_Pixel(
                                            (this).cast_const(),
                                            coord,
                                            &mut xpixel,
                                            &mut ypixel,
                                        )
                                    }) {
                                        let mut cellptr: *mut CellClass = (&mut (*(unsafe {
                                            MapClass::operator_index_25(&raw mut (*(this as *mut MapClass)), coord)
                                        }))
                                            as *mut CellClass);
                                        if (unsafe {
                                            CellClass::Is_Mapped(
                                                &raw const (*(cellptr).cast_const()),
                                                (*PlayerPtr_56_get_mut()),
                                            )
                                        }) || (*Debug_Unshroud_84_get_mut()) {
                                            (unsafe {
                                                CellClass::Draw_It_16(
                                                    &raw mut (*cellptr),
                                                    xpixel,
                                                    ypixel,
                                                )
                                            });
                                        }
                                        if (!(unsafe {
                                            CellClass::Is_Visible(
                                                &raw const (*(cellptr).cast_const()),
                                                (*PlayerPtr_56_get_mut()),
                                            )
                                        })) && (!(*Debug_Unshroud_84_get_mut())) {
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
                let mut y: i32 = -(unsafe { Coord_YLepton_41((*this).TacticalCoord) });
                'loop_: while ((y) <= ((*this).TacLeptonHeight as i32)) {
                    'for_body: {
                        {
                            let mut x: i32 = -(unsafe { Coord_XLepton_40((*this).TacticalCoord) });
                            'loop__15: while ((x) <= ((*this).TacLeptonWidth as i32)) {
                                'for_body_13: {
                                    let mut coord: u32 = (unsafe {
                                        Coord_Add_35(
                                            (*this).TacticalCoord,
                                            (unsafe { XY_Coord_30((x as u16), (y as u16)) }),
                                        )
                                    });
                                    let mut cell: i16 = (unsafe { Coord_Cell_33(coord) });
                                    coord = (unsafe {
                                        Coord_Whole_36((unsafe { Cell_Coord_34(cell) }))
                                    });
                                    if (unsafe { DisplayClass::In_View((this).cast_const(), cell) })
                                        && (unsafe {
                                            DisplayClass::Is_Cell_Flagged((this).cast_const(), cell)
                                        })
                                    {
                                        let mut xpixel: i32 = 0_i32;
                                        let mut ypixel: i32 = 0_i32;
                                        if (unsafe {
                                            DisplayClass::Coord_To_Pixel(
                                                (this).cast_const(),
                                                coord,
                                                &mut xpixel,
                                                &mut ypixel,
                                            )
                                        }) {
                                            let mut cellptr: *mut CellClass = (&mut (*(unsafe {
                                                MapClass::operator_index_25(&raw mut (*(this as *mut MapClass)), coord)
                                            }))
                                                as *mut CellClass);
                                            if (unsafe {
                                                CellClass::Is_Visible(
                                                    &raw const (*(cellptr).cast_const()),
                                                    (*PlayerPtr_56_get_mut()),
                                                )
                                            }) {
                                                break 'for_body_13;
                                            }
                                            let mut shadow: i32 = -2_i32;
                                            if (unsafe {
                                                CellClass::Is_Mapped(
                                                    &raw const (*(cellptr).cast_const()),
                                                    (*PlayerPtr_56_get_mut()),
                                                )
                                            }) {
                                                shadow = (unsafe {
                                                    DisplayClass::Cell_Shadow(
                                                        (this).cast_const(),
                                                        cell,
                                                        (*PlayerPtr_56_get_mut()),
                                                    )
                                                });
                                            }
                                            if ((shadow) >= (0)) {
                                                (unsafe {
                                                    CC_Draw_Shape_175(
                                                        (*ShadowShapes_120_get_mut()),
                                                        shadow,
                                                        xpixel,
                                                        ypixel,
                                                        WindowNumberType_WINDOW_TACTICAL,
                                                        (*SHAPE_GHOST_21_get_mut()),
                                                        std::ptr::null(),
                                                        ((*ShadowTrans_121_get_mut())
                                                        .as_mut_ptr()
                                                            as *const c_void),
                                                    )
                                                });
                                            } else {
                                                if ((shadow) != (-1_i32)) {
                                                    let mut ww: i32 = 24;
                                                    let mut hh: i32 = 24;
                                                    if ((unsafe {
                                                        let _width: i32 = (unsafe {
                                                            Lepton_To_Pixel_44(
                                                                (*this).TacLeptonWidth,
                                                            )
                                                        });
                                                        let _height: i32 = (unsafe {
                                                            Lepton_To_Pixel_44(
                                                                (*this).TacLeptonHeight,
                                                            )
                                                        });
                                                        Clip_Rect_157(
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
                                                            GraphicBufferClass :: Fill_Rect ( &raw mut ( * (*LogicPage_71_get_mut()) ) , _x1 , _y1 , _x2 , _y2 , ( ColorType_BLACK as i32 ) , )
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
pub unsafe fn Next_Object(this: *const Self, mut object: *mut ObjectClass) -> *mut ObjectClass {
        let mut firstobj: *mut ObjectClass = std::ptr::null_mut();
        let mut foundmatch: bool = false;
        if (object).is_null() {
            foundmatch = true;
        }
        {
            let mut uindex: u32 = 0_u32;
            'loop_: while ((uindex)
                < ((unsafe {
                    LayerClass::Count(
                        &raw const (*Layer_104_get_mut())
                            [(LayerType_LAYER_GROUND) as usize],
                    )
                }) as u32))
            {
                'for_body: {
                    let mut obj: *mut ObjectClass = (unsafe {
                        LayerClass::operator_index(
                            &raw const (*Layer_104_get_mut())
                                [(LayerType_LAYER_GROUND) as usize],
                            (uindex as i32),
                        )
                    });
                    if (!((obj).is_null()))
                        && (unsafe {
                            ObjectClass::Is_Players_Army(&raw const (*(obj).cast_const()))
                        })
                    {
                        if (firstobj).is_null() {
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
pub unsafe fn Prev_Object(this: *const Self, mut object: *mut ObjectClass) -> *mut ObjectClass {
        let mut firstobj: *mut ObjectClass = std::ptr::null_mut();
        let mut foundmatch: bool = false;
        if (object).is_null() {
            foundmatch = true;
        }
        {
            let mut uindex: i32 = ((unsafe {
                LayerClass::Count(
                    &raw const (*Layer_104_get_mut())
                        [(LayerType_LAYER_GROUND) as usize],
                )
            }) - (1));
            'loop_: while ((uindex) >= (0)) {
                'for_body: {
                    let mut obj: *mut ObjectClass = (unsafe {
                        LayerClass::operator_index(
                            &raw const (*Layer_104_get_mut())
                                [(LayerType_LAYER_GROUND) as usize],
                            uindex,
                        )
                    });
                    if (!((obj).is_null()))
                        && (unsafe {
                            ObjectClass::Is_Players_Army(&raw const (*(obj).cast_const()))
                        })
                    {
                        if (firstobj).is_null() {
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
pub unsafe fn Pixel_To_Coord(this: *const Self, mut x: i32, mut y: i32) -> u32 {
        x -= (*this).TacPixelX;
        x = ((unsafe { Pixel_To_Lepton_45(x) }) as i32);
        y -= (*this).TacPixelY;
        y = ((unsafe { Pixel_To_Lepton_45(y) }) as i32);
        if (*IgnoreViewConstraints_123_get_mut())
            || (((x as u32) < ((*this).TacLeptonWidth as u32))
                && ((y as u32) < ((*this).TacLeptonHeight as u32)))
        {
            return (unsafe {
                Coord_Add_35(
                    (*this).TacticalCoord,
                    (unsafe { XY_Coord_30((x as u16), (y as u16)) }),
                )
            });
        }
        return ((0) as u32);
    }
pub unsafe fn Calculated_Cell(
        this: *const Self,
        mut dir: SourceType,
        mut waypoint: i32,
        mut cell: i16,
        mut loco: SpeedType,
        mut zonecheck: bool,
        mut mzone: MZoneType,
    ) -> i16 {
        let mut vert: bool = false;
        let mut horz: bool = false;
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let mut punt: i16 = 0_i16;
        let mut zone: i32 = -1_i32;
        let mut trycell: i16 = (-1_i32 as i16);
        if ((waypoint) != (-1_i32)) {
            trycell = (*Scen_82_get_mut()).Waypoint
                [(waypoint) as usize];
        }
        if ((trycell as i32) == (-1_i32)) {
            trycell = cell;
        }
        if (zonecheck) && ((trycell as i32) != (-1_i32)) {
            zone = ((*(unsafe { MapClass::operator_index_28(&raw const (*(this as *const MapClass)), trycell) })).Zones
                [(mzone) as usize] as i32);
        }
        if ((trycell as i32) != (-1_i32)) {
            x = ((unsafe { Cell_X_27(trycell) }) - ((*this).MapCellX));
            x = (if ((x)
                < ((-(unsafe { Cell_X_27(trycell) }))
                    + (((*this).MapCellX) + ((*this).MapCellWidth))))
            {
                (x)
            } else {
                ((-(unsafe { Cell_X_27(trycell) })) + (((*this).MapCellX) + ((*this).MapCellWidth)))
            });
            y = ((unsafe { Cell_Y_28(trycell) }) - ((*this).MapCellY));
            y = (if ((y)
                < ((-(unsafe { Cell_Y_28(trycell) }))
                    + (((*this).MapCellY) + ((*this).MapCellHeight))))
            {
                (y)
            } else {
                ((-(unsafe { Cell_Y_28(trycell) }))
                    + (((*this).MapCellY) + ((*this).MapCellHeight)))
            });
            if ((x) < (y)) {
                vert = true;
                horz = false;
                if (((unsafe { Cell_X_27(trycell) }) - ((*this).MapCellX))
                    < (((*this).MapCellWidth) / (2)))
                {
                    x = -1_i32;
                } else {
                    x = (*this).MapCellWidth;
                }
                y = ((unsafe { Cell_Y_28(trycell) }) - ((*this).MapCellY));
            } else {
                vert = false;
                horz = true;
                if (((unsafe { Cell_Y_28(trycell) }) - ((*this).MapCellY))
                    < (((*this).MapCellHeight) / (2)))
                {
                    y = -1_i32;
                } else {
                    y = (*this).MapCellHeight;
                }
                x = ((unsafe { Cell_X_27(trycell) }) - ((*this).MapCellX));
            }
        }
        if (!(vert)) && (!(horz)) {
            'switch: {
                match { (dir as i32) } {
                    __v if __v == (SourceType_SOURCE_SOUTH as i32) => {
                        horz = true;
                        y = (*this).MapCellHeight;
                        x = (unsafe { Random_Pick_153(0, (((*this).MapCellWidth) - (1))) });
                        break 'switch;
                    }
                    __v if __v == (SourceType_SOURCE_EAST as i32) => {
                        vert = true;
                        x = (*this).MapCellWidth;
                        y = (unsafe { Random_Pick_153(0, (((*this).MapCellHeight) - (1))) });
                        break 'switch;
                    }
                    __v if __v == (SourceType_SOURCE_WEST as i32) => {
                        vert = true;
                        x = -1_i32;
                        y = (unsafe { Random_Pick_153(0, (((*this).MapCellHeight) - (1))) });
                        break 'switch;
                    }
                    _ => {
                        horz = true;
                        y = -1_i32;
                        x = (unsafe { Random_Pick_153(0, (((*this).MapCellWidth) - (1))) });
                        break 'switch;
                    }
                }
            };
        }
        punt = (unsafe {
            let _x: i32 = ((x) + ((*this).MapCellX));
            let _y: i32 = ((y) + ((*this).MapCellY));
            XY_Cell_29(_x, _y)
        });
        if vert {
            let mut modifier: i32 = if ((x) > ((*this).MapCellX)) {
                -1_i32
            } else {
                1
            };
            {
                let mut index: i32 = 0;
                'loop_: while ((index) < ((*this).MapCellHeight)) {
                    'for_body: {
                        let mut trycell: i16 = (unsafe {
                            let _x: i32 = ((x) + ((*this).MapCellX));
                            let _y: i32 =
                                ((((y) + (index)) % ((*this).MapCellHeight)) + ((*this).MapCellY));
                            XY_Cell_29(_x, _y)
                        });
                        if (unsafe {
                            let _outcell: i16 = trycell;
                            let _incell: i16 = (((trycell as i32) + (modifier)) as i16);
                            DisplayClass::Good_Reinforcement_Cell(
                                this, _outcell, _incell, loco, zone, mzone,
                            )
                        }) {
                            return (trycell);
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
        if horz {
            let mut modifier: i32 = if ((y) > ((*this).MapCellY)) {
                -128_i32
            } else {
                128
            };
            {
                let mut index: i32 = 0;
                'loop_: while ((index) < ((*this).MapCellWidth)) {
                    'for_body: {
                        let mut trycell: i16 = (unsafe {
                            let _x: i32 =
                                ((((x) + (index)) % ((*this).MapCellWidth)) + ((*this).MapCellX));
                            let _y: i32 = ((y) + ((*this).MapCellY));
                            XY_Cell_29(_x, _y)
                        });
                        if (unsafe {
                            let _outcell: i16 = trycell;
                            let _incell: i16 = (((trycell as i32) + (modifier)) as i16);
                            DisplayClass::Good_Reinforcement_Cell(
                                this, _outcell, _incell, loco, zone, mzone,
                            )
                        }) {
                            return (trycell);
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
        return (punt);
    }
pub unsafe fn Good_Reinforcement_Cell(
        this: *const Self,
        mut outcell: i16,
        mut incell: i16,
        mut loco: SpeedType,
        mut zone: i32,
        mut mzone: MZoneType,
    ) -> bool {
        if !(unsafe {
            CellClass::Is_Clear_To_Move(
                &raw const (*(unsafe { MapClass::operator_index_28(&raw const (*(this as *const MapClass)), outcell) })),
                loco,
                false,
                false,
                -1_i32,
                MZoneType_MZONE_NORMAL,
            )
        }) {
            return (false);
        }
        if !(unsafe {
            CellClass::Is_Clear_To_Move(
                &raw const (*(unsafe { MapClass::operator_index_28(&raw const (*(this as *const MapClass)), incell) })),
                loco,
                false,
                false,
                zone,
                mzone,
            )
        }) {
            return (false);
        }
        if !((unsafe {
            CellClass::Cell_Techno(
                &raw const (*(unsafe { MapClass::operator_index_28(&raw const (*(this as *const MapClass)), outcell) })),
            )
        })
        .is_null())
        {
            return (false);
        }
        if !((unsafe {
            CellClass::Cell_Techno(
                &raw const (*(unsafe { MapClass::operator_index_28(&raw const (*(this as *const MapClass)), incell) })),
            )
        })
        .is_null())
        {
            return (false);
        }
        return (true);
    }
pub unsafe fn Select_These(
        this: *mut Self,
        mut coord1: u32,
        mut coord2: u32,
        mut additive: bool,
    ) {
        let mut tcoord: u32 = (*this).TacticalCoord;
        coord1 = (unsafe { Coord_Add_35(tcoord, coord1) });
        coord2 = (unsafe { Coord_Add_35(tcoord, coord2) });
        let mut x1: i32 = ((unsafe { Coord_X_31(coord1) }) as i32);
        let mut x2: i32 = ((unsafe { Coord_X_31(coord2) }) as i32);
        let mut y1: i32 = ((unsafe { Coord_Y_32(coord1) }) as i32);
        let mut y2: i32 = ((unsafe { Coord_Y_32(coord2) }) as i32);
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
            (unsafe { Unselect_All_187() });
        }
        (*AllowVoice_64_get_mut()) = true;
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    LayerClass::Count(
                        &raw const (*Layer_104_get_mut())
                            [(LayerType_LAYER_GROUND) as usize],
                    )
                }))
            {
                'for_body: {
                    let mut obj: *mut ObjectClass = (unsafe {
                        LayerClass::operator_index(
                            &raw const (*Layer_104_get_mut())
                                [(LayerType_LAYER_GROUND) as usize],
                            index,
                        )
                    });
                    let mut ocoord: u32 =
                        (unsafe { ObjectClass::Center_Coord(&raw const (*(obj).cast_const())) });
                    let mut x: i32 = ((unsafe { Coord_X_31(ocoord) }) as i32);
                    let mut y: i32 = ((unsafe { Coord_Y_32(ocoord) }) as i32);
                    let mut hptr: *mut HouseClass = (unsafe {
                        HouseClass::As_Pointer(
                            (unsafe { ObjectClass::Owner(&raw const (*(obj).cast_const())) }),
                        )
                    });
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
                                (*PlayerPtr_56_get_mut()),
                            )
                        }))))
                        && ((x) >= (x1)))
                        && ((x) <= (x2)))
                        && ((y) >= (y1)))
                        && ((y) <= (y2))
                    {
                        let mut old_allow_voice: bool =
                            (*AllowVoice_64_get_mut());
                        let mut is_player_controlled: bool =
                            (!((hptr).is_null())) && ((*hptr).IsPlayerControl);
                        (*AllowVoice_64_get_mut()) =
                            (((*AllowVoice_64_get_mut())
                                as i32)
                                & (is_player_controlled as i32))
                                != 0;
                        if (unsafe { ObjectClass::Select(&raw mut (*(obj as *mut ObjectClass)), true) }) {
                            if is_player_controlled {
                                old_allow_voice = false;
                            }
                        }
                        (*AllowVoice_64_get_mut()) =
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
                        &raw const (*Aircraft_61_get_mut()),
                    )
                }))
            {
                'for_body: {
                    let mut aircraft: *mut AircraftClass = (unsafe {
                        TypedPtrList_AircraftClass_::Ptr(
                            &raw const (*Aircraft_61_get_mut()),
                            air_index,
                        )
                    });
                    let mut ocoord: u32 =
                        (unsafe { ObjectClass::Center_Coord(&raw const (*(aircraft as *const ObjectClass))) });
                    let mut x: i32 = ((unsafe { Coord_X_31(ocoord) }) as i32);
                    let mut y: i32 = ((unsafe { Coord_Y_32(ocoord) }) as i32);
                    if (((((((*(*aircraft).Class).IsSelectable)
                        && (!(unsafe {
                            TechnoClass::Is_Cloaked_2(&raw const (*(aircraft as *const TechnoClass)),
                                (*PlayerPtr_56_get_mut()),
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
                            (*AllowVoice_64_get_mut());
                        let mut is_player_controlled: bool = (*(*aircraft).House).IsPlayerControl;
                        (*AllowVoice_64_get_mut()) =
                            (((*AllowVoice_64_get_mut())
                                as i32)
                                & (is_player_controlled as i32))
                                != 0;
                        if (unsafe { ObjectClass::Select(&raw mut (*(aircraft as *mut ObjectClass)), true) }) {
                            if is_player_controlled {
                                old_allow_voice = false;
                            }
                        }
                        (*AllowVoice_64_get_mut()) =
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
                    DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                        &raw const (*CurrentObject_63_get_mut()),
                    )
                }))
                && ((!(player_controlled_units)) || (!(non_player_controlled_units)))
            {
                'for_body: {
                    let mut hptr: *mut HouseClass = (unsafe {
                        HouseClass::As_Pointer(
                            (unsafe {
                                ObjectClass :: Owner ( &raw const ( * ( ( * ( unsafe { DynamicVectorArrayClass_ObjectClass_ptr__20__0_ :: operator_index_5 ( &raw mut (*CurrentObject_63_get_mut()) , ( i as u32 ) , ) } ) ) ) .cast_const() ) , )
                            }),
                        )
                    });
                    if (*hptr).IsPlayerControl {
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
                        DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                            &raw const (*CurrentObject_63_get_mut()),
                        )
                    }))
                {
                    'for_body: {
                        let mut hptr: *mut HouseClass = (unsafe {
                            HouseClass::As_Pointer(
                                (unsafe {
                                    ObjectClass :: Owner ( &raw const ( * ( ( * ( unsafe { DynamicVectorArrayClass_ObjectClass_ptr__20__0_ :: operator_index_5 ( &raw mut (*CurrentObject_63_get_mut()) , ( i as u32 ) , ) } ) ) ) .cast_const() ) , )
                                }),
                            )
                        });
                        if !((*hptr).IsPlayerControl) {
                            let mut count_before: i32 = (unsafe {
                                DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                                    &raw const (*CurrentObject_63_get_mut()),
                                )
                            });
                            (unsafe {
                                ObjectClass::Unselect(
                                    &raw mut (*(*(unsafe {
                                        DynamicVectorArrayClass_ObjectClass_ptr__20__0_ :: operator_index_5 ( &raw mut (*CurrentObject_63_get_mut()) , ( i as u32 ) , )
                                    }))),
                                )
                            });
                            if ((count_before)
                                <= (unsafe {
                                    DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                                        &raw const (*CurrentObject_63_get_mut()),
                                    )
                                }))
                            {
                                (unsafe {
                                    GlyphX_Debug_Print_170(
                                        c"Select_These failed to remove an object".as_ptr(),
                                    )
                                });
                                (unsafe {
                                    let mut _object: *const *mut ObjectClass = &(*(unsafe {
                                        DynamicVectorArrayClass_ObjectClass_ptr__20__0_ :: operator_index_5 ( &raw mut (*CurrentObject_63_get_mut()) , ( i as u32 ) , )
                                    }));
                                    DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Delete_9(
                                        &raw mut (*CurrentObject_63_get_mut()),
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
                        DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                            &raw const (*CurrentObject_63_get_mut()),
                        )
                    }))
                {
                    'for_body: {
                        let mut exclude: bool = (unsafe {
                            should_exclude_from_selection_237(
                                (*(unsafe {
                                    DynamicVectorArrayClass_ObjectClass_ptr__20__0_ :: operator_index_5 ( &raw mut (*CurrentObject_63_get_mut()) , ( i as u32 ) , )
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
                            DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                                &raw const (*CurrentObject_63_get_mut()),
                            )
                        }))
                    {
                        'for_body: {
                            if (unsafe {
                                should_exclude_from_selection_237(
                                    (*(unsafe {
                                        DynamicVectorArrayClass_ObjectClass_ptr__20__0_ :: operator_index_5 ( &raw mut (*CurrentObject_63_get_mut()) , ( i as u32 ) , )
                                    })),
                                )
                            }) {
                                let mut count_before: i32 = (unsafe {
                                    DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                                        &raw const (*CurrentObject_63_get_mut()),
                                    )
                                });
                                (unsafe {
                                    ObjectClass::Unselect(
                                        &raw mut (*(*(unsafe {
                                            DynamicVectorArrayClass_ObjectClass_ptr__20__0_ :: operator_index_5 ( &raw mut (*CurrentObject_63_get_mut()) , ( i as u32 ) , )
                                        }))),
                                    )
                                });
                                if ((count_before)
                                    <= (unsafe {
                                        DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                                            &raw const (*CurrentObject_63_get_mut()),
                                        )
                                    }))
                                {
                                    (unsafe {
                                        GlyphX_Debug_Print_170(
                                            c"Select_These failed to remove an object".as_ptr(),
                                        )
                                    });
                                    (unsafe {
                                        let mut _object: *const *mut ObjectClass = &(*(unsafe {
                                            DynamicVectorArrayClass_ObjectClass_ptr__20__0_ :: operator_index_5 ( &raw mut (*CurrentObject_63_get_mut()) , ( i as u32 ) , )
                                        }));
                                        DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Delete_9(
                                            &raw mut (*CurrentObject_63_get_mut()),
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
        (*AllowVoice_64_get_mut()) = true;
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
                                Bound_222(
                                    y,
                                    0,
                                    (((*this).TacPixelY)
                                        + (unsafe { Lepton_To_Pixel_44((*this).TacLeptonHeight) })),
                                )
                            });
                            DisplayClass::Click_Cell_Calc((this).cast_const(), x1, _y)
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
                                Bound_222(
                                    y,
                                    0,
                                    (((*this).TacPixelY)
                                        + (unsafe { Lepton_To_Pixel_44((*this).TacLeptonHeight) })),
                                )
                            });
                            DisplayClass::Click_Cell_Calc((this).cast_const(), x2, _y)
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
                                Bound_222(
                                    x,
                                    0,
                                    (((*this).TacPixelX)
                                        + (unsafe { Lepton_To_Pixel_44((*this).TacLeptonWidth) })),
                                )
                            });
                            DisplayClass::Click_Cell_Calc((this).cast_const(), _x, y1)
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
                                Bound_222(
                                    x,
                                    0,
                                    (((*this).TacPixelX)
                                        + (unsafe { Lepton_To_Pixel_44((*this).TacLeptonWidth) })),
                                )
                            });
                            DisplayClass::Click_Cell_Calc((this).cast_const(), _x, y2)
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
            let mut index: i32 = 0_i32;
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    LayerClass::Count(
                        &raw const (*Layer_104_get_mut())
                            [(LayerType_LAYER_TOP) as usize],
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        ObjectClass::Mark(
                            &raw mut (*(unsafe {
                                LayerClass::operator_index(
                                    &raw const (*Layer_104_get_mut())[(LayerType_LAYER_TOP) as usize],
                                    index,
                                )
                            })),
                            MarkType_MARK_CHANGE,
                        )
                    });
                }
                index.postfix_inc();
            }
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    LayerClass::Count(
                        &raw const (*Layer_104_get_mut())
                            [(LayerType_LAYER_AIR) as usize],
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        ObjectClass::Mark(
                            &raw mut (*(unsafe {
                                LayerClass::operator_index(
                                    &raw const (*Layer_104_get_mut())[(LayerType_LAYER_AIR) as usize],
                                    index,
                                )
                            })),
                            MarkType_MARK_CHANGE,
                        )
                    });
                }
                index.postfix_inc();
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
                    if (((*this).IsTargettingMode as i32) != (SpecialWeaponType_SPC_NONE as i32)) {
                        (*this).IsTargettingMode = SpecialWeaponType_SPC_NONE;
                    } else {
                        (unsafe { Unselect_All_187() });
                    }
                }
            }
        }
        (unsafe {
            MapClass::Set_Default_Mouse(this as *mut MapClass,
                MouseType_MOUSE_NORMAL,
                (*Map_124_get_mut()).IsSmall,
            )
        });
    }
pub unsafe fn Mouse_Left_Up(
        this: *mut Self,
        mut cell: i16,
        mut shadow: bool,
        mut object: *mut ObjectClass,
        mut action: ActionType,
        mut wsmall: bool,
    ) {
        (*this).IsTentative = (false as u32);
        let mut target: i32 = (*TARGET_NONE_54_get_mut());
        if !((object).is_null()) {
            target = (unsafe { ObjectClass::As_Target(&raw const (*(object).cast_const())) });
        } else {
            if ((cell as i32) != (-1_i32)) {
                target = (unsafe { As_Target_172(cell) });
            }
        }
        if shadow {
            match (action as i32) {
                __v if __v == (ActionType_ACTION_NO_DEPLOY as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_NO_DEPLOY, wsmall)
                    });
                }
                __v if __v == (ActionType_ACTION_NO_ENTER as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_NO_ENTER, wsmall)
                    });
                }
                __v if __v == (ActionType_ACTION_NO_GREPAIR as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_NO_GREPAIR, wsmall)
                    });
                }
                __v if __v == (ActionType_ACTION_DAMAGE as i32) => {
                    (unsafe { MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_NORMAL, wsmall) });
                }
                __v if __v == (ActionType_ACTION_GREPAIR as i32) => {
                    (unsafe { MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_NORMAL, wsmall) });
                }
                __v if __v == (ActionType_ACTION_GUARD_AREA as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_AREA_GUARD, wsmall)
                    });
                }
                __v if __v == (ActionType_ACTION_NONE as i32) => {
                    (unsafe { MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_NORMAL, wsmall) });
                }
                __v if __v == (ActionType_ACTION_NO_SELL as i32)
                    || __v == (ActionType_ACTION_SELL as i32)
                    || __v == (ActionType_ACTION_SELL_UNIT as i32) =>
                {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_NO_SELL_BACK, wsmall)
                    });
                }
                __v if __v == (ActionType_ACTION_NO_REPAIR as i32)
                    || __v == (ActionType_ACTION_REPAIR as i32) =>
                {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_NO_REPAIR, wsmall)
                    });
                }
                __v if __v == (ActionType_ACTION_NUKE_BOMB as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_NUCLEAR_BOMB, wsmall)
                    });
                }
                __v if __v == (ActionType_ACTION_AIR_STRIKE as i32)
                    || __v == (ActionType_ACTION_PARA_BOMB as i32)
                    || __v == (ActionType_ACTION_PARA_INFANTRY as i32)
                    || __v == (ActionType_ACTION_SPY_MISSION as i32)
                    || __v == (ActionType_ACTION_IRON_CURTAIN as i32) =>
                {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_AIR_STRIKE, wsmall)
                    });
                }
                __v if __v == (ActionType_ACTION_CHRONOSPHERE as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_CHRONO_SELECT, wsmall)
                    });
                }
                __v if __v == (ActionType_ACTION_CHRONO2 as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_CHRONO_DEST, wsmall)
                    });
                }
                __v if __v == (ActionType_ACTION_HEAL as i32) => {
                    (unsafe { MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_HEAL, wsmall) });
                }
                __v if __v == (ActionType_ACTION_NOMOVE as i32) => {
                    if ((unsafe {
                        DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                            &raw const (*CurrentObject_63_get_mut()),
                        )
                    }) != 0)
                    {
                        let mut mouse_type: MouseType = MouseType_MOUSE_NO_MOVE;
                        {
                            let mut i: i32 = 0;
                            'loop_: while ((i)
                                < (unsafe {
                                    DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                                        &raw const (*CurrentObject_63_get_mut()),
                                    )
                                }))
                            {
                                'for_body: {
                                    if (((unsafe {
                                        ObjectClass :: What_Am_I ( &raw const ( * ( ( * ( unsafe { DynamicVectorArrayClass_ObjectClass_ptr__20__0_ :: operator_index_5 ( &raw mut (*CurrentObject_63_get_mut()) , ( i as u32 ) , ) } ) ) ) .cast_const() ) , )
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
                        (unsafe { MapClass::Set_Default_Mouse(this as *mut MapClass, mouse_type, wsmall) });
                    } else {
                        (unsafe { MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_CAN_MOVE, wsmall) });
                    }
                }
                _ => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_CAN_MOVE, wsmall)
                    });
                }
            }
        } else {
            match (action as i32) {
                __v if __v == (ActionType_ACTION_NO_DEPLOY as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_NO_DEPLOY, wsmall)
                    });
                }
                __v if __v == (ActionType_ACTION_NO_ENTER as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_NO_ENTER, wsmall)
                    });
                }
                __v if __v == (ActionType_ACTION_NO_GREPAIR as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_NO_GREPAIR, wsmall)
                    });
                }
                __v if __v == (ActionType_ACTION_DAMAGE as i32) => {
                    (unsafe { MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_DAMAGE, wsmall) });
                }
                __v if __v == (ActionType_ACTION_GREPAIR as i32) => {
                    (unsafe { MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_GREPAIR, wsmall) });
                }
                __v if __v == (ActionType_ACTION_TOGGLE_SELECT as i32)
                    || __v == (ActionType_ACTION_SELECT as i32) =>
                {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_CAN_SELECT, wsmall)
                    });
                }
                __v if __v == (ActionType_ACTION_MOVE as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_CAN_MOVE, wsmall)
                    });
                }
                __v if __v == (ActionType_ACTION_GUARD_AREA as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_AREA_GUARD, wsmall)
                    });
                }
                __v if __v == (ActionType_ACTION_ATTACK as i32) => {
                    if (((unsafe { Target_Legal_173(target) })
                        && ((unsafe {
                            DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                                &raw const (*CurrentObject_63_get_mut()),
                            )
                        }) == (1)))
                        && (unsafe {
                            ObjectClass :: Is_Techno ( &raw const ( * ( ( * ( unsafe { DynamicVectorArrayClass_ObjectClass_ptr__20__0_ :: operator_index_5 ( &raw mut (*CurrentObject_63_get_mut()) , 0_u32 , ) } ) ) ) .cast_const() ) , )
                        }))
                        && (unsafe {
                            TechnoClass :: In_Range ( &raw const ( * ( ( ( ( * ( unsafe { DynamicVectorArrayClass_ObjectClass_ptr__20__0_ :: operator_index_5 ( &raw mut (*CurrentObject_63_get_mut()) , 0_u32 , ) } ) ) as *mut TechnoClass ) ) ) .cast_const() ) , target , 0 , )
                        })
                    {
                        (unsafe {
                            MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_STAY_ATTACK, wsmall)
                        });
                    } else {
                        (unsafe {
                            MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_CAN_ATTACK, wsmall)
                        });
                    }
                }
                __v if __v == (ActionType_ACTION_HARVEST as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_CAN_ATTACK, wsmall)
                    });
                }
                __v if __v == (ActionType_ACTION_SABOTAGE as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_DEMOLITIONS, wsmall)
                    });
                }
                __v if __v == (ActionType_ACTION_ENTER as i32)
                    || __v == (ActionType_ACTION_CAPTURE as i32) =>
                {
                    (unsafe { MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_ENTER, wsmall) });
                }
                __v if __v == (ActionType_ACTION_NOMOVE as i32) => {
                    (unsafe { MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_NO_MOVE, wsmall) });
                }
                __v if __v == (ActionType_ACTION_NO_SELL as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_NO_SELL_BACK, wsmall)
                    });
                }
                __v if __v == (ActionType_ACTION_NO_REPAIR as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_NO_REPAIR, wsmall)
                    });
                }
                __v if __v == (ActionType_ACTION_SELF as i32) => {
                    (unsafe { MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_DEPLOY, wsmall) });
                }
                __v if __v == (ActionType_ACTION_REPAIR as i32) => {
                    (unsafe { MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_REPAIR, wsmall) });
                }
                __v if __v == (ActionType_ACTION_SELL_UNIT as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_SELL_UNIT, wsmall)
                    });
                }
                __v if __v == (ActionType_ACTION_SELL as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_SELL_BACK, wsmall)
                    });
                }
                __v if __v == (ActionType_ACTION_NUKE_BOMB as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_NUCLEAR_BOMB, wsmall)
                    });
                }
                __v if __v == (ActionType_ACTION_AIR_STRIKE as i32)
                    || __v == (ActionType_ACTION_PARA_BOMB as i32)
                    || __v == (ActionType_ACTION_PARA_INFANTRY as i32)
                    || __v == (ActionType_ACTION_SPY_MISSION as i32)
                    || __v == (ActionType_ACTION_IRON_CURTAIN as i32) =>
                {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_AIR_STRIKE, wsmall)
                    });
                }
                __v if __v == (ActionType_ACTION_CHRONOSPHERE as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_CHRONO_SELECT, wsmall)
                    });
                }
                __v if __v == (ActionType_ACTION_CHRONO2 as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_CHRONO_DEST, wsmall)
                    });
                }
                __v if __v == (ActionType_ACTION_HEAL as i32) => {
                    (unsafe { MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_HEAL, wsmall) });
                }
                __v if __v == (ActionType_ACTION_TOGGLE_PRIMARY as i32) => {
                    (unsafe { MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_DEPLOY, wsmall) });
                }
                _ => {
                    (unsafe { MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_NORMAL, wsmall) });
                }
            }
        }
    }
pub unsafe fn Mouse_Left_Release(
        this: *mut Self,
        mut cell: i16,
        mut x: i32,
        mut y: i32,
        mut object: *mut ObjectClass,
        mut action: ActionType,
        mut wsmall: bool,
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
                        &raw mut (*OutList_94_get_mut()),
                        &mut _ev,
                    )
                });
            } else {
                (unsafe {
                    Speak_169((*VOX_DEPLOY_22_get_mut()))
                });
            }
        } else {
            if ((*this).IsRubberBand != 0) {
                (unsafe { DisplayClass::Refresh_Band(this) });
                (unsafe {
                    let _coord1: u32 = (unsafe {
                        let _x: i32 = (*this).BandX;
                        let _y: i32 = (*this).BandY;
                        XYP_Coord_46(_x, _y)
                    });
                    let _coord2: u32 = (unsafe { XYP_Coord_46(x, y) });
                    DisplayClass::Select_These(this, _coord1, _coord2, false)
                });
                (unsafe { MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_NORMAL, wsmall) });
                (*this).IsRubberBand = (false as u32);
                (*this).IsTentative = (false as u32);
                (*Map_124_get_mut()).IsToRedraw =
                    (true as u32);
                (unsafe {
                    MapClass::Flag_To_Redraw(
                        &raw mut (*(Map_124_get_mut() as *mut DisplayClass as *mut MapClass)),
                        false,
                    )
                });
            } else {
                if ((action as i32) == (ActionType_ACTION_TOGGLE_SELECT as i32)) {
                    if (!(!(object).is_null()))
                        || (!((unsafe {
                            DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                                &raw const (*CurrentObject_63_get_mut()),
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
                        (unsafe { Unselect_All_Except_188(object) });
                        (unsafe {
                            MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_NORMAL, wsmall)
                        });
                    }
                }
                if (((action as i32) != (ActionType_ACTION_NONE as i32))
                    && ((action as i32) != (ActionType_ACTION_SELECT as i32)))
                    && ((action as i32) != (ActionType_ACTION_TOGGLE_SELECT as i32))
                {
                    let mut doflash: bool = true;
                    (*AllowVoice_64_get_mut()) = true;
                    (*FormMove_65_get_mut()) = false;
                    (*FormSpeed_66_get_mut()) =
                        SpeedType_SPEED_WHEEL;
                    (*FormMaxSpeed_67_get_mut()) =
                        MPHType_MPH_LIGHT_SPEED;
                    if (((action as i32) == (ActionType_ACTION_MOVE as i32))
                        || ((action as i32) == (ActionType_ACTION_NOMOVE as i32)))
                        && ((unsafe {
                            DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                                &raw const (*CurrentObject_63_get_mut()),
                            )
                        }) != 0)
                    {
                        let mut group: i32 = 254;
                        if (unsafe {
                            ObjectClass :: Is_Foot ( &raw const ( * ( ( * ( unsafe { DynamicVectorArrayClass_ObjectClass_ptr__20__0_ :: operator_index_5 ( &raw mut (*CurrentObject_63_get_mut()) , 0_u32 , ) } ) ) ) .cast_const() ) , )
                        }) {
                            group = (*((*(unsafe {
                                DynamicVectorArrayClass_ObjectClass_ptr__20__0_::operator_index_5(
                                    &raw mut (*CurrentObject_63_get_mut()),
                                    0_u32,
                                )
                            })) as *mut FootClass))
                                .Group;
                        }
                        (*FormMove_65_get_mut()) = true;
                        {
                            let mut index: i32 = 0;
                            'loop_: while ((index)
                                < (unsafe {
                                    DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                                        &raw const (*CurrentObject_63_get_mut()),
                                    )
                                }))
                            {
                                'for_body: {
                                    let mut tobject : *const ObjectClass = ( ( * ( unsafe { DynamicVectorArrayClass_ObjectClass_ptr__20__0_ :: operator_index_5 ( &raw mut (*CurrentObject_63_get_mut()) , ( index as u32 ) , ) } ) ) ) .cast_const() ;
                                    if (((unsafe { ObjectClass::Is_Foot(&raw const (*(tobject as *const ObjectClass))) })
                                        as i32)
                                        == (false as i32))
                                    {
                                        (*FormMove_65_get_mut()) = false;
                                        break 'loop_;
                                    }
                                    let mut foot: *const FootClass =
                                        (tobject as *mut FootClass).cast_const();
                                    if (((*foot).Group) != (group))
                                        || (((*foot).XFormOffset as u32) == (2147483648_u32))
                                    {
                                        (*FormMove_65_get_mut()) = false;
                                        break 'loop_;
                                    }
                                    let mut maxspeed: MPHType = (*(unsafe {
                                        TechnoClass::Techno_Type_Class(&raw const (*(foot as *const TechnoClass)))
                                    }))
                                    .MaxSpeed;
                                    if ((maxspeed as i32)
                                        < ((*FormMaxSpeed_67_get_mut()) as i32))
                                    {
                                        (*FormMaxSpeed_67_get_mut()) = maxspeed;
                                        (*FormSpeed_66_get_mut()) = (*(unsafe {
                                            TechnoClass::Techno_Type_Class(&raw const (*(foot as *const TechnoClass)))
                                        }))
                                        .Speed;
                                    }
                                }
                                index.postfix_inc();
                            }
                        }
                        if (*FormMove_65_get_mut()) {
                            {
                                let mut index: i32 = 0;
                                'loop_: while ((index)
                                    < (unsafe {
                                        LayerClass::Count(
                                            &raw const (*(Logic_62_get_mut() as *mut LogicClass as *const LayerClass)),
                                        )
                                    }))
                                {
                                    'for_body: {
                                        let mut obj: *const ObjectClass = (unsafe {
                                            LayerClass::operator_index(
                                                &raw const (*(Logic_62_get_mut() as *mut LogicClass as *const LayerClass)),
                                                index,
                                            )
                                        })
                                        .cast_const();
                                        if (unsafe {
                                            ObjectClass::Is_Selected_By_Player(&raw const (*(obj as *const ObjectClass)))
                                        }) {
                                            break 'for_body;
                                        }
                                        if !(unsafe { ObjectClass::Is_Foot(&raw const (*(obj as *const ObjectClass))) }) {
                                            break 'for_body;
                                        }
                                        let mut foot: *const FootClass =
                                            (obj as *mut FootClass).cast_const();
                                        if !(unsafe {
                                            ObjectClass::Is_Owned_By_Player(&raw const (*(foot as *const ObjectClass)))
                                        }) {
                                            break 'for_body;
                                        }
                                        if (((*foot).Group) == (group)) {
                                            (*FormMove_65_get_mut()) = false;
                                            break 'loop_;
                                        }
                                    }
                                    index.postfix_inc();
                                }
                            }
                        }
                    }
                    {
                        let mut index: i32 = 0;
                        'loop_: while ((index)
                            < (unsafe {
                                DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                                    &raw const (*CurrentObject_63_get_mut()),
                                )
                            }))
                        {
                            'for_body: {
                                let mut tobject: *mut ObjectClass = (*(unsafe {
                                    DynamicVectorArrayClass_ObjectClass_ptr__20__0_ :: operator_index_5 ( &raw mut (*CurrentObject_63_get_mut()) , ( index as u32 ) , )
                                }));
                                if !((object).is_null()) {
                                    (unsafe {
                                        let _action: ActionType = (unsafe {
                                            ObjectClass::What_Action_24(
                                                &raw const (*(tobject).cast_const()),
                                                (object).cast_const(),
                                            )
                                        });
                                        let mut _object: *const ObjectClass = (object).cast_const();
                                        ObjectClass::Active_Click_With_22(&raw mut (*(tobject as *mut ObjectClass)),
                                            _action,
                                            _object,
                                        )
                                    });
                                } else {
                                    let mut newmove: i16 = cell;
                                    let mut whatami: i32 = ((unsafe {
                                        ObjectClass::What_Am_I(&raw const (*(tobject).cast_const()))
                                    })
                                        as i32);
                                    if ((action as i32) == (ActionType_ACTION_MOVE as i32))
                                        && (unsafe {
                                            ObjectClass::Is_Foot(
                                                &raw const (*(tobject).cast_const()),
                                            )
                                        })
                                    {
                                        let mut oldisform: i32 = 0_i32;
                                        let mut foot: *mut FootClass = (tobject as *mut FootClass);
                                        oldisform = ((*foot).IsFormationMove as i32);
                                        (*foot).IsFormationMove = (*FormMove_65_get_mut());
                                        if (*FormMove_65_get_mut()) && (((*foot).Group) != (255))
                                        {
                                            newmove = (unsafe {
                                                FootClass::Adjust_Dest(
                                                    &raw const (*(foot).cast_const()),
                                                    cell,
                                                )
                                            });
                                        }
                                        (*foot).IsFormationMove = (oldisform != 0);
                                    }
                                    (unsafe {
                                        let _action: ActionType = (unsafe {
                                            ObjectClass::What_Action_25(
                                                &raw const (*(tobject).cast_const()),
                                                cell,
                                            )
                                        });
                                        ObjectClass::Active_Click_With_23(&raw mut (*(tobject as *mut ObjectClass)),
                                            _action,
                                            newmove,
                                        )
                                    });
                                }
                                (*AllowVoice_64_get_mut()) =
                                    false;
                            }
                            index.postfix_inc();
                        }
                    }
                    (*AllowVoice_64_get_mut()) = true;
                    (*FormMove_65_get_mut()) = false;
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
                                (unsafe { TargetClass_174((object).cast_const()) }),
                            );
                            EventListClass::Add(
                                &raw mut (*OutList_94_get_mut()),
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
                                            (unsafe { TargetClass_174((object).cast_const()) }),
                                        );
                                        EventListClass::Add(
                                            &raw mut (*OutList_94_get_mut()),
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
                                    (unsafe { TargetClass_174((object).cast_const()) }),
                                );
                                EventListClass::Add(
                                    &raw mut (*OutList_94_get_mut()),
                                    &mut _ev,
                                )
                            });
                        } else {
                            (unsafe {
                                let mut _ev: EventClass = std::mem::zeroed();
                                EventClass::construct_3(
                                    &raw mut _ev,
                                    EventClass_EventType_SELLCELL,
                                    cell,
                                );
                                EventListClass::Add(
                                    &raw mut (*OutList_94_get_mut()),
                                    &mut _ev,
                                )
                            });
                        }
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
                                &raw mut (*OutList_94_get_mut()),
                                &mut _ev,
                            )
                        });
                    }
                    if ((action as i32) == (ActionType_ACTION_PARA_BOMB as i32)) {
                        (unsafe {
                            let mut _ev: EventClass = std::mem::zeroed();
                            EventClass::construct_4(
                                &raw mut _ev,
                                EventClass_EventType_SPECIAL_PLACE,
                                SpecialWeaponType_SPC_PARA_BOMB,
                                cell,
                            );
                            EventListClass::Add(
                                &raw mut (*OutList_94_get_mut()),
                                &mut _ev,
                            )
                        });
                    }
                    if ((action as i32) == (ActionType_ACTION_PARA_INFANTRY as i32)) {
                        (unsafe {
                            let mut _ev: EventClass = std::mem::zeroed();
                            EventClass::construct_4(
                                &raw mut _ev,
                                EventClass_EventType_SPECIAL_PLACE,
                                SpecialWeaponType_SPC_PARA_INFANTRY,
                                cell,
                            );
                            EventListClass::Add(
                                &raw mut (*OutList_94_get_mut()),
                                &mut _ev,
                            )
                        });
                    }
                    if ((action as i32) == (ActionType_ACTION_SPY_MISSION as i32)) {
                        (unsafe {
                            let mut _ev: EventClass = std::mem::zeroed();
                            EventClass::construct_4(
                                &raw mut _ev,
                                EventClass_EventType_SPECIAL_PLACE,
                                SpecialWeaponType_SPC_SPY_MISSION,
                                cell,
                            );
                            EventListClass::Add(
                                &raw mut (*OutList_94_get_mut()),
                                &mut _ev,
                            )
                        });
                    }
                    if ((action as i32) == (ActionType_ACTION_IRON_CURTAIN as i32)) {
                        (unsafe {
                            let mut _ev: EventClass = std::mem::zeroed();
                            EventClass::construct_4(
                                &raw mut _ev,
                                EventClass_EventType_SPECIAL_PLACE,
                                SpecialWeaponType_SPC_IRON_CURTAIN,
                                cell,
                            );
                            EventListClass::Add(
                                &raw mut (*OutList_94_get_mut()),
                                &mut _ev,
                            )
                        });
                    }
                    if ((action as i32) == (ActionType_ACTION_CHRONOSPHERE as i32)) {
                        (unsafe {
                            let mut _ev: EventClass = std::mem::zeroed();
                            EventClass::construct_4(
                                &raw mut _ev,
                                EventClass_EventType_SPECIAL_PLACE,
                                SpecialWeaponType_SPC_CHRONOSPHERE,
                                cell,
                            );
                            EventListClass::Add(
                                &raw mut (*OutList_94_get_mut()),
                                &mut _ev,
                            )
                        });
                    }
                    if ((action as i32) == (ActionType_ACTION_CHRONO2 as i32)) {
                        (unsafe {
                            let mut _ev: EventClass = std::mem::zeroed();
                            EventClass::construct_4(
                                &raw mut _ev,
                                EventClass_EventType_SPECIAL_PLACE,
                                (SpecialWeaponType_SPC_COUNT),
                                cell,
                            );
                            EventListClass::Add(
                                &raw mut (*OutList_94_get_mut()),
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
            && (((*this).IsTargettingMode as i32) == (SpecialWeaponType_SPC_NONE as i32)))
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
                    Bound_222(
                        x,
                        0,
                        ((unsafe { Lepton_To_Pixel_44((*this).TacLeptonWidth) }) - (1)),
                    )
                });
                y = (unsafe {
                    Bound_222(
                        y,
                        0,
                        ((unsafe { Lepton_To_Pixel_44((*this).TacLeptonHeight) }) - (1)),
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
                        Bound_222(
                            x,
                            0,
                            ((unsafe { Lepton_To_Pixel_44((*this).TacLeptonWidth) }) - (1)),
                        )
                    });
                    y = (unsafe {
                        Bound_222(
                            y,
                            0,
                            ((unsafe { Lepton_To_Pixel_44((*this).TacLeptonHeight) }) - (1)),
                        )
                    });
                    (*this).NewX = x;
                    (*this).NewY = y;
                    (*this).IsToRedraw = (true as u32);
                    (unsafe { MapClass::Flag_To_Redraw(this as *mut MapClass, false) });
                    let mut index: i32 = 0_i32;
                    index = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            LayerClass::Count(
                                &raw const (*Layer_104_get_mut())[(LayerType_LAYER_TOP) as usize],
                            )
                        }))
                    {
                        'for_body: {
                            (unsafe {
                                ObjectClass::Mark(
                                    &raw mut (*(unsafe {
                                        LayerClass::operator_index(
                                            &raw const (*Layer_104_get_mut())
                                                [(LayerType_LAYER_TOP) as usize],
                                            index,
                                        )
                                    })),
                                    MarkType_MARK_CHANGE,
                                )
                            });
                        }
                        index.postfix_inc();
                    }
                    index = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            LayerClass::Count(
                                &raw const (*Layer_104_get_mut())[(LayerType_LAYER_AIR) as usize],
                            )
                        }))
                    {
                        'for_body: {
                            (unsafe {
                                ObjectClass::Mark(
                                    &raw mut (*(unsafe {
                                        LayerClass::operator_index(
                                            &raw const (*Layer_104_get_mut())
                                                [(LayerType_LAYER_AIR) as usize],
                                            index,
                                        )
                                    })),
                                    MarkType_MARK_CHANGE,
                                )
                            });
                        }
                        index.postfix_inc();
                    }
                }
            }
        }
    }
pub unsafe fn Set_Tactical_Position(this: *mut Self, mut coord: u32) {
        let mut xx: i32 = 0;
        let mut yy: i32 = 0;
        (unsafe {
            let _w: i32 = ((*this).TacLeptonWidth as i32);
            let _h: i32 = ((*this).TacLeptonHeight as i32);
            let _width: i32 = (((unsafe { Cell_To_Lepton_42((*this).MapCellWidth) }) as i32)
                + (*GlyphXClientSidebarWidthInLeptons_88_get_mut()));
            let _height: i32 = ((unsafe { Cell_To_Lepton_42((*this).MapCellHeight) }) as i32);
            Confine_Rect_156(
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
                (((xx) + ((unsafe { Cell_To_Lepton_42((*this).MapCellX) }) as i32)) as u16);
            let _y: u16 =
                (((yy) + ((unsafe { Cell_To_Lepton_42((*this).MapCellY) }) as i32)) as u16);
            XY_Coord_30(_x, _y)
        });
        if ((*ScenarioInit_86_get_mut()) != 0) {
            (*this).TacticalCoord = coord;
        }
        (*this).DesiredTacticalCoord = coord;
        (*this).IsToRedraw = (true as u32);
        (unsafe { MapClass::Flag_To_Redraw(this as *mut MapClass, false) });
    }
pub unsafe fn Compute_Start_Pos(this: *mut Self, mut x: *mut i32, mut y: *mut i32) {
        (*x) = 0;
        (*y) = 0;
        let mut num: i32 = 0;
        let mut i: i32 = 0_i32;
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                TypedPtrList_InfantryClass_::Count(
                    &raw const (*Infantry_57_get_mut()),
                )
            }))
        {
            'for_body: {
                let mut infp: *mut InfantryClass = (unsafe {
                    TypedPtrList_InfantryClass_::Ptr(
                        &raw const (*Infantry_57_get_mut()),
                        i,
                    )
                });
                if (!((*infp).IsInLimbo))
                    && (unsafe { ObjectClass::Is_Owned_By_Player(&raw const (*(infp as *const ObjectClass))) })
                {
                    (*x) += ((unsafe { Coord_XCell_38((*infp).Coord) }) as i32);
                    (*y) += ((unsafe { Coord_YCell_39((*infp).Coord) }) as i32);
                    num.postfix_inc();
                }
            }
            i.postfix_inc();
        }
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                TypedPtrList_UnitClass_::Count(
                    &raw const (*Units_58_get_mut()),
                )
            }))
        {
            'for_body: {
                let mut unitp: *mut UnitClass = (unsafe {
                    TypedPtrList_UnitClass_::Ptr(
                        &raw const (*Units_58_get_mut()),
                        i,
                    )
                });
                if (!((*unitp).IsInLimbo))
                    && (unsafe { ObjectClass::Is_Owned_By_Player(&raw const (*(unitp as *const ObjectClass))) })
                {
                    (*x) += ((unsafe { Coord_XCell_38((*unitp).Coord) }) as i32);
                    (*y) += ((unsafe { Coord_YCell_39((*unitp).Coord) }) as i32);
                    num.postfix_inc();
                }
            }
            i.postfix_inc();
        }
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                TypedPtrList_BuildingClass_::Count(
                    &raw const (*Buildings_59_get_mut()),
                )
            }))
        {
            'for_body: {
                let mut bldgp: *mut BuildingClass = (unsafe {
                    TypedPtrList_BuildingClass_::Ptr(
                        &raw const (*Buildings_59_get_mut()),
                        i,
                    )
                });
                if (!((*bldgp).IsInLimbo))
                    && (unsafe { ObjectClass::Is_Owned_By_Player(&raw const (*(bldgp as *const ObjectClass))) })
                {
                    (*x) += (((unsafe { Coord_XCell_38((*bldgp).Coord) }) as i32) * (16));
                    (*y) += (((unsafe { Coord_YCell_39((*bldgp).Coord) }) as i32) * (16));
                    num += 16;
                }
            }
            i.postfix_inc();
        }
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                TypedPtrList_VesselClass_::Count(
                    &raw const (*Vessels_60_get_mut()),
                )
            }))
        {
            'for_body: {
                let mut bldgp: *mut VesselClass = (unsafe {
                    TypedPtrList_VesselClass_::Ptr(
                        &raw const (*Vessels_60_get_mut()),
                        i,
                    )
                });
                if (!((*bldgp).IsInLimbo))
                    && (unsafe { ObjectClass::Is_Owned_By_Player(&raw const (*(bldgp as *const ObjectClass))) })
                {
                    (*x) += ((unsafe { Coord_XCell_38((*bldgp).Coord) }) as i32);
                    (*y) += ((unsafe { Coord_YCell_39((*bldgp).Coord) }) as i32);
                    num.postfix_inc();
                }
            }
            i.postfix_inc();
        }
        if ((num) > (0)) {
            (*x) /= num;
        } else {
            (*x) = 0;
        }
        if ((num) > (0)) {
            (*y) /= num;
        } else {
            (*y) = 0;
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
            if (mode) && ((*(*PlayerPtr_56_get_mut())).BScan) {
                (*this).IsSellMode = (true as u32);
                (unsafe { Unselect_All_187() });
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
            if (mode) && ((*(*PlayerPtr_56_get_mut())).BScan) {
                (*this).IsRepairMode = (true as u32);
                (unsafe { Unselect_All_187() });
            } else {
                (*this).IsRepairMode = (false as u32);
                (unsafe { MapClass::Revert_Mouse_Shape(this as *mut MapClass) });
            }
        }
    }
pub unsafe fn In_View(this: *const Self, mut cell: i16) -> bool {
        if (((cell as i32) & (49152)) != 0) {
            return (false);
        }
        let mut coord: u32 = (unsafe { Coord_Whole_36((unsafe { Cell_Coord_34(cell) })) });
        let mut tcoord: u32 = (unsafe { Coord_Whole_36((*this).TacticalCoord) });
        if ((((unsafe { Coord_X_31(coord) }) as i32) - ((unsafe { Coord_X_31(tcoord) }) as i32))
            > ((((*this).TacLeptonWidth as i32) + (256)) - (1)))
        {
            return (false);
        }
        if ((((unsafe { Coord_Y_32(coord) }) as i32) - ((unsafe { Coord_Y_32(tcoord) }) as i32))
            > ((((*this).TacLeptonHeight as i32) + (256)) - (1)))
        {
            return (false);
        }
        return (true);
    }
pub unsafe fn Closest_Free_Spot(this: *const Self, mut coord: u32, mut any: bool) -> u32 {
        if (((coord as i64) & (2147516416_i64)) != 0) {
            return ((8388736) as u32);
        }
        return (unsafe {
            let _coord: u32 = coord;
            CellClass::Closest_Free_Spot(
                &raw const (*(unsafe {
                    MapClass::operator_index_25(
                        &raw mut (*(Map_124_get_mut() as *mut DisplayClass as *mut MapClass)),
                        coord,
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
                    MapClass::operator_index_25(
                        &raw mut (*(Map_124_get_mut() as *mut DisplayClass as *mut MapClass)),
                        coord,
                    )
                })),
                _spot,
            )
        });
    }
pub unsafe fn Center_Map(this: *mut Self, mut center: u32) -> u32 {
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let mut centerit: bool = false;
        if ((unsafe {
            DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                &raw const (*CurrentObject_63_get_mut()),
            )
        }) != 0)
        {
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                            &raw const (*CurrentObject_63_get_mut()),
                        )
                    }))
                {
                    'for_body: {
                        let mut coord: u32 = (unsafe {
                            ObjectClass :: Center_Coord ( &raw const ( * ( ( * ( unsafe { DynamicVectorArrayClass_ObjectClass_ptr__20__0_ :: operator_index_5 ( &raw mut (*CurrentObject_63_get_mut()) , ( index as u32 ) , ) } ) ) ) .cast_const() ) , )
                        });
                        x += ((unsafe { Coord_X_31(coord) }) as i32);
                        y += ((unsafe { Coord_Y_32(coord) }) as i32);
                    }
                    index.postfix_inc();
                }
            }
            x /= (unsafe {
                DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                    &raw const (*CurrentObject_63_get_mut()),
                )
            });
            y /= (unsafe {
                DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                    &raw const (*CurrentObject_63_get_mut()),
                )
            });
            centerit = true;
        }
        if ((center as i64) != (0_i64)) {
            x = ((unsafe { Coord_X_31(center) }) as i32);
            y = ((unsafe { Coord_Y_32(center) }) as i32);
            centerit = true;
        }
        if centerit {
            center = (unsafe { XY_Coord_30((x as u16), (y as u16)) });
            x = ((x) - (((*this).TacLeptonWidth as i32) / (2)));
            if ((x) < ((unsafe { Cell_To_Lepton_42((*this).MapCellX) }) as i32)) {
                x = ((unsafe { Cell_To_Lepton_42((*this).MapCellX) }) as i32);
            }
            y = ((y) - (((*this).TacLeptonHeight as i32) / (2)));
            if ((y) < ((unsafe { Cell_To_Lepton_42((*this).MapCellY) }) as i32)) {
                y = ((unsafe { Cell_To_Lepton_42((*this).MapCellY) }) as i32);
            }
            (unsafe {
                DisplayClass::Set_Tactical_Position(
                    this,
                    (unsafe { XY_Coord_30((x as u16), (y as u16)) }),
                )
            });
            return center;
        }
        return 0_u32;
    }
pub unsafe fn Encroach_Shadow(this: *mut Self, mut house: *mut HouseClass) {
        let mut cell: i16 = 0_i16;
        cell = 0_i16;
        'loop_: while ((cell as i32) < ((128) * (128))) {
            'for_body: {
                if !(unsafe { MapClass::In_Radar(this as *mut MapClass, cell) }) {
                    break 'for_body;
                }
                let mut cellptr: *mut CellClass =
                    (&mut (*(unsafe { MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), cell) }))
                        as *mut CellClass);
                if (unsafe { CellClass::Is_Visible(&raw const (*(cellptr).cast_const()), house) })
                    || (!(unsafe {
                        CellClass::Is_Mapped(&raw const (*(cellptr).cast_const()), house)
                    }))
                {
                    break 'for_body;
                }
                (*cellptr).IsToShroud = true;
            }
            cell.postfix_inc();
        }
        cell = 0_i16;
        'loop_: while ((cell as i32) < ((128) * (128))) {
            'for_body: {
                if !(unsafe { MapClass::In_Radar(this as *mut MapClass, cell) }) {
                    break 'for_body;
                }
                if (*(unsafe { MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), cell) })).IsToShroud {
                    (*(unsafe { MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), cell) }))
                        .IsToShroud = false;
                    (unsafe { DisplayClass::Shroud_Cell(this, cell, house) });
                }
            }
            cell.postfix_inc();
        }
        (unsafe { DisplayClass::All_To_Look(this, house, false) });
        (unsafe { MapClass::Flag_To_Redraw(this as *mut MapClass, true) });
    }
pub unsafe fn Shroud_Cell(this: *mut Self, mut cell: i16, mut house: *mut HouseClass) {
        if (*house).IsGPSActive {
            if (unsafe {
                CellClass::Is_Jamming(
                    &raw const (*(unsafe { MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), cell) })),
                    house,
                )
            }) {
                return;
            }
        }
        if !(unsafe { MapClass::In_Radar(this as *mut MapClass, cell) }) {
            return;
        }
        let mut cellptr: *mut CellClass =
            (&mut (*(unsafe { MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), cell) }))
                as *mut CellClass);
        if (unsafe { CellClass::Is_Mapped(&raw const (*(cellptr).cast_const()), house) }) {
            (unsafe { CellClass::Set_Mapped(&raw mut (*cellptr), house, false) });
            (unsafe { CellClass::Set_Visible(&raw mut (*cellptr), house, false) });
            (unsafe { CellClass::Redraw_Objects(&raw mut (*cellptr), false) });
            {
                let mut dir: FacingType = FacingType_FACING_FIRST;
                'loop_: while ((dir as i32) < (FacingType_FACING_COUNT as i32)) {
                    'for_body: {
                        let mut c: i16 = (unsafe { Adjacent_Cell_49(cell, dir) });
                        let mut cptr: *mut CellClass =
                            (&mut (*(unsafe { MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), c) }))
                                as *mut CellClass);
                        if ((c as i32) != (cell as i32)) {
                            (unsafe { CellClass::Set_Visible(&raw mut (*cptr), house, false) });
                        }
                        (unsafe { CellClass::Redraw_Objects(&raw mut (*cptr), false) });
                    }
                    (unsafe {
                        let _n: *mut FacingType = &mut dir;
                        operator_post_inc_7(_n, 0)
                    });
                }
            }
        }
    }
pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) {
        let name: *const c_char = c"Map".as_ptr();
        let mut x: i32 =
            (unsafe { CCINIClass::Get_Int(&raw const (*ini), name, c"X".as_ptr(), 1) });
        let mut y: i32 =
            (unsafe { CCINIClass::Get_Int(&raw const (*ini), name, c"Y".as_ptr(), 1) });
        let mut w: i32 = (unsafe {
            CCINIClass::Get_Int(&raw const (*ini), name, c"Width".as_ptr(), ((128) - (2)))
        });
        let mut h: i32 = (unsafe {
            CCINIClass::Get_Int(&raw const (*ini), name, c"Height".as_ptr(), ((128) - (2)))
        });
        (unsafe { MapClass::Set_Map_Dimensions(this as *mut MapClass, x, y, w, h) });
        (*Scen_82_get_mut()).Theater = (unsafe {
            CCINIClass::Get_TheaterType(
                &raw const (*ini),
                name,
                c"Theater".as_ptr(),
                TheaterType_THEATER_TEMPERATE,
            )
        });
        if (((*Scen_82_get_mut()).Theater as i32)
            == (TheaterType_THEATER_NONE as i32))
        {
            (*Scen_82_get_mut()).Theater =
                TheaterType_THEATER_TEMPERATE;
        }
        if (((*Scen_82_get_mut()).Theater as i32)
            != ((*LastTheater_78_get_mut()) as i32))
        {
            (unsafe { Reset_Theater_Shapes_217() });
        }
        (unsafe {
            MapClass::Init(this as *mut MapClass,
                (*Scen_82_get_mut()).Theater,
            )
        });
        (unsafe {
            TerrainTypeClass::Init(
                (*Scen_82_get_mut()).Theater,
            )
        });
        (unsafe {
            TemplateTypeClass::Init(
                (*Scen_82_get_mut()).Theater,
            )
        });
        (unsafe {
            OverlayTypeClass::Init(
                (*Scen_82_get_mut()).Theater,
            )
        });
        (unsafe {
            UnitTypeClass::Init((*Scen_82_get_mut()).Theater)
        });
        (unsafe {
            InfantryTypeClass::Init(
                (*Scen_82_get_mut()).Theater,
            )
        });
        (unsafe {
            BuildingTypeClass::Init(
                (*Scen_82_get_mut()).Theater,
            )
        });
        (unsafe {
            BulletTypeClass::Init((*Scen_82_get_mut()).Theater)
        });
        (unsafe {
            AnimTypeClass::Init((*Scen_82_get_mut()).Theater)
        });
        (unsafe {
            AircraftTypeClass::Init(
                (*Scen_82_get_mut()).Theater,
            )
        });
        (unsafe {
            VesselTypeClass::Init((*Scen_82_get_mut()).Theater)
        });
        (unsafe {
            SmudgeTypeClass::Init((*Scen_82_get_mut()).Theater)
        });
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (*WAYPT_COUNT_26_get_mut())) {
                'for_body: {
                    let mut buf: [c_char; 20] = [(0 as c_char); 20];
                    (unsafe {
                        cnc_sprintf(buf.as_mut_ptr(), c"%d".as_ptr(), Box::new([(i).into()]))
                    });
                    (*Scen_82_get_mut()).Waypoint
                        [(i) as usize] = ((unsafe {
                        CCINIClass::Get_Int(
                            &raw const (*ini),
                            c"Waypoints".as_ptr(),
                            (buf.as_mut_ptr()).cast_const(),
                            -1_i32,
                        )
                    }) as i16);
                    if (((*Scen_82_get_mut()).Waypoint
                        [(i) as usize] as i32)
                        != (-1_i32))
                    {
                        (*(unsafe {
                            MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)),
                                (*Scen_82_get_mut()).Waypoint
                                    [(i) as usize],
                            )
                        }))
                        .IsWaypoint = true;
                    }
                }
                i.postfix_inc();
            }
        }
        if (((*Scen_82_get_mut()).Waypoint
            [(*WAYPT_HOME_23_get_mut()) as usize]
            as i32)
            == (-1_i32))
        {
            (*Scen_82_get_mut()).Waypoint
                [(*WAYPT_HOME_23_get_mut()) as usize] = (unsafe {
                let _x: i32 = (((*this).MapCellX) + ((5) * (2)));
                let _y: i32 = (((*this).MapCellY) + ((4) * (2)));
                XY_Cell_29(_x, _y)
            });
        }
        (*Scen_82_get_mut()).Views[(0) as usize] = {
            (*Scen_82_get_mut()).Views[(1) as usize] = {
                (*Scen_82_get_mut()).Views[(2) as usize] = {
                    (*Scen_82_get_mut()).Views[(3) as usize] =
                        (*Scen_82_get_mut()).Waypoint
                            [(*WAYPT_HOME_23_get_mut())
                                as usize];
                    (*Scen_82_get_mut()).Views[(3) as usize]
                };
                (*Scen_82_get_mut()).Views[(2) as usize]
            };
            (*Scen_82_get_mut()).Views[(1) as usize]
        };
        (unsafe {
            DisplayClass::Set_Tactical_Position(
                this,
                (unsafe {
                    Cell_Coord_34(
                        (((((*Scen_82_get_mut()).Waypoint
                            [(*WAYPT_HOME_23_get_mut())
                                as usize] as i32)
                            - (((128) * (4)) * (2)))
                            - ((5) * (2))) as i16),
                    )
                }),
            )
        });
        let mut len: i32 =
            (unsafe { CCINIClass::Entry_Count(&raw const (*ini), c"CellTriggers".as_ptr()) });
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (len)) {
                'for_body: {
                    let mut cellentry: *const c_char = (unsafe {
                        CCINIClass::Get_Entry(&raw const (*ini), c"CellTriggers".as_ptr(), index)
                    });
                    let mut tp: *mut TriggerTypeClass = (unsafe {
                        CCINIClass::Get_TriggerType(
                            &raw const (*ini),
                            c"CellTriggers".as_ptr(),
                            cellentry,
                        )
                    });
                    let mut cell: i16 = ((unsafe { cnc_atoi(cellentry) }) as i16);
                    if (!((tp).is_null()))
                        && (!(unsafe {
                            TriggerPtr::Is_Valid(
                                &raw const (*(unsafe {
                                    MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), cell)
                                }))
                                .Trigger,
                            )
                        }))
                    {
                        let mut tt: *mut TriggerClass = (unsafe { Find_Or_Make_191(tp) });
                        if !(tt).is_null() {
                            (*tt).AttachCount.postfix_inc();
                            (*tt).Cell = cell;
                            (unsafe {
                                TriggerPtr::operator_assign_4(
                                    &raw mut (*(unsafe {
                                        MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), cell)
                                    }))
                                    .Trigger,
                                    tt,
                                )
                            });
                        }
                    }
                }
                index.postfix_inc();
            }
        };
        len = (unsafe {
            let _buffer: *mut c_void =
                ((*_staging_buffer_81_get_mut()).as_mut_ptr()
                    as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<[c_char; 32000]>() as i32);
            CCINIClass::Get_UUBlock(
                &raw const (*ini),
                (*MAPPACK_241_get_mut()),
                _buffer,
                _size,
            )
        });
        let mut bstraw: BufferStraw = std::mem::zeroed();
    BufferStraw::construct(&raw mut bstraw, 
                ((*_staging_buffer_81_get_mut()).as_mut_ptr()
                    as *mut c_void),
                len
            );
        (unsafe {
            MapClass::Read_Binary(
                &raw mut (*(Map_124_get_mut() as *mut DisplayClass as *mut MapClass)),
                &mut bstraw,
            )
        });
        (*LastTheater_78_get_mut()) =
            (*Scen_82_get_mut()).Theater;
    }
pub unsafe fn Write_INI(this: *mut Self, ini: *mut CCINIClass) {
        let mut entry: [c_char; 20] = [(0 as c_char); 20];
        (unsafe {
            CCINIClass::Clear(
                &raw mut (*ini),
                (*NAME_242_get_mut()),
            )
        });
        (unsafe {
            CCINIClass::Put_TheaterType(
                &raw mut (*ini),
                (*NAME_242_get_mut()),
                c"Theater".as_ptr(),
                (*Scen_82_get_mut()).Theater,
            )
        });
        (unsafe {
            CCINIClass::Put_Int(
                &raw mut (*ini),
                (*NAME_242_get_mut()),
                c"X".as_ptr(),
                (*this).MapCellX,
            )
        });
        (unsafe {
            CCINIClass::Put_Int(
                &raw mut (*ini),
                (*NAME_242_get_mut()),
                c"Y".as_ptr(),
                (*this).MapCellY,
            )
        });
        (unsafe {
            CCINIClass::Put_Int(
                &raw mut (*ini),
                (*NAME_242_get_mut()),
                c"Width".as_ptr(),
                (*this).MapCellWidth,
            )
        });
        (unsafe {
            CCINIClass::Put_Int(
                &raw mut (*ini),
                (*NAME_242_get_mut()),
                c"Height".as_ptr(),
                (*this).MapCellHeight,
            )
        });
        (unsafe {
            CCINIClass::Clear(
                &raw mut (*ini),
                (*WAYNAME_243_get_mut()),
            )
        });
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (*WAYPT_COUNT_26_get_mut())) {
                'for_body: {
                    if (((*Scen_82_get_mut()).Waypoint
                        [(i) as usize] as i32)
                        != (-1_i32))
                    {
                        (unsafe {
                            cnc_sprintf(entry.as_mut_ptr(), c"%d".as_ptr(), Box::new([(i).into()]))
                        });
                        (unsafe {
                            CCINIClass::Put_Int(
                                &raw mut (*ini),
                                (*WAYNAME_243_get_mut()),
                                (entry.as_mut_ptr()).cast_const(),
                                ((*Scen_82_get_mut()).Waypoint
                                    [(i) as usize] as i32),
                            )
                        });
                    }
                }
                i.postfix_inc();
            }
        };
        (unsafe {
            CCINIClass::Clear(
                &raw mut (*ini),
                (*CELLTRIG_244_get_mut()),
            )
        });
        {
            let mut cell: i16 = 0_i16;
            'loop_: while ((cell as i32) < ((128) * (128))) {
                'for_body: {
                    if (unsafe {
                        TriggerPtr::Is_Valid(
                            &raw const (*(unsafe {
                                MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), cell)
                            }))
                            .Trigger,
                        )
                    }) {
                        let mut tp: *mut TriggerClass = (unsafe {
                            TriggerPtr::to_pmutTriggerClass(
                                &raw const (*(unsafe {
                                    MapClass::operator_index_26(&raw mut (*(this as *mut MapClass)), cell)
                                }))
                                .Trigger,
                            )
                        });
                        if !((tp).is_null()) {
                            (unsafe {
                                cnc_sprintf(
                                    entry.as_mut_ptr(),
                                    c"%d".as_ptr(),
                                    Box::new([(cell as i32).into()]),
                                )
                            });
                            (unsafe {
                                CCINIClass::Put_TriggerType(
                                    &raw mut (*ini),
                                    (*CELLTRIG_244_get_mut()),
                                    (entry.as_mut_ptr()).cast_const(),
                                    (*tp).Class,
                                )
                            });
                        }
                    }
                }
                cell.postfix_inc();
            }
        };
        let mut bpipe: BufferPipe = std::mem::zeroed();
        BufferPipe::construct(
            &raw mut bpipe,
            ((*_staging_buffer_81_get_mut()).as_mut_ptr() as *mut c_void),
            (::std::mem::size_of::<[c_char; 32000]>() as i32),
        );
        let mut len: i32 = (unsafe {
            MapClass::Write_Binary(
                &raw mut (*(Map_124_get_mut() as *mut DisplayClass as *mut MapClass)),
                &mut bpipe,
            )
        });
        (unsafe {
            CCINIClass::Clear(
                &raw mut (*ini),
                (*MAPPACK_245_get_mut()),
            )
        });
        if (len != 0) {
            (unsafe {
                CCINIClass::Put_UUBlock(
                    &raw mut (*ini),
                    (*MAPPACK_245_get_mut()),
                    ((*_staging_buffer_81_get_mut())
                        .as_mut_ptr() as *const c_void),
                    len,
                )
            });
        }
    }
pub unsafe fn All_To_Look(this: *mut Self, mut house: *mut HouseClass, mut units_only: bool) {
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    LayerClass::Count(
                        &raw const (*Layer_104_get_mut())
                            [(LayerType_LAYER_GROUND) as usize],
                    )
                }))
            {
                'for_body: {
                    let mut object: *mut ObjectClass = (unsafe {
                        LayerClass::operator_index(
                            &raw const (*Layer_104_get_mut())
                                [(LayerType_LAYER_GROUND) as usize],
                            index,
                        )
                    });
                    if (!((object).is_null()))
                        && (unsafe { ObjectClass::Is_Techno(&raw const (*(object).cast_const())) })
                    {
                        let mut tech: *mut TechnoClass = (object as *mut TechnoClass);
                        if (((unsafe { ObjectClass::What_Am_I(&raw const (*(tech as *const ObjectClass))) }) as i32)
                            == (RTTIType_RTTI_BUILDING as i32))
                            && (units_only)
                        {
                            break 'for_body;
                        }
                        if (((*tech).House) == (house)) {
                            if (unsafe {
                                TechnoClass::Is_Discovered_By_Player(
                                    &raw const (*(tech).cast_const()),
                                    house,
                                )
                            }) {
                                (unsafe { ObjectClass::Look(&raw mut (*(object as *mut ObjectClass))) });
                            }
                        } else {
                            if ((((unsafe { ObjectClass::What_Am_I(&raw const (*(tech as *const ObjectClass))) }) as i32)
                                == (RTTIType_RTTI_BUILDING as i32))
                                && ((*Rule_92_get_mut())
                                    .IsAllyReveal))
                                && (unsafe {
                                    HouseClass::Is_Ally_5(
                                        &raw const (*((*tech).House).cast_const()),
                                        house,
                                    )
                                })
                            {
                                (unsafe { ObjectClass::Look(&raw mut (*(tech as *mut ObjectClass))) });
                            }
                        }
                    }
                }
                index.postfix_inc();
            }
        }
    }
pub unsafe fn Constrained_Look(
        this: *mut Self,
        mut center: u32,
        mut distance: u16,
        mut house: *mut HouseClass,
    ) {
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    LayerClass::Count(
                        &raw const (*Layer_104_get_mut())
                            [(LayerType_LAYER_GROUND) as usize],
                    )
                }))
            {
                'for_body: {
                    let mut object: *mut ObjectClass = (unsafe {
                        LayerClass::operator_index(
                            &raw const (*Layer_104_get_mut())
                                [(LayerType_LAYER_GROUND) as usize],
                            index,
                        )
                    });
                    if (!((object).is_null()))
                        && (unsafe { ObjectClass::Is_Techno(&raw const (*(object).cast_const())) })
                    {
                        let mut tech: *mut TechnoClass = (object as *mut TechnoClass);
                        if (((*Session_91_get_mut()).Type
                            as i32)
                            != (GameType_GAME_GLYPHX_MULTIPLAYER as i32))
                        {
                            if (*(*tech).House).IsPlayerControl {
                                if ((*tech).IsDiscoveredByPlayer)
                                    && ((unsafe {
                                        Distance_52(
                                            (unsafe {
                                                ObjectClass::Center_Coord(&raw const (*(tech as *const ObjectClass)))
                                            }),
                                            center,
                                        )
                                    }) <= ((((*(unsafe {
                                        TechnoClass::Techno_Type_Class(
                                            &raw const (*(tech).cast_const()),
                                        )
                                    }))
                                    .SightRange)
                                        * (256))
                                        + (distance as i32)))
                                {
                                    (unsafe { ObjectClass::Look(&raw mut (*(object as *mut ObjectClass))) });
                                }
                            } else {
                                if (((((unsafe { ObjectClass::What_Am_I(&raw const (*(tech as *const ObjectClass))) })
                                    as i32)
                                    == (RTTIType_RTTI_BUILDING as i32))
                                    && ((*Rule_92_get_mut())
                                        .IsAllyReveal))
                                    && (unsafe {
                                        HouseClass::Is_Ally_5(
                                            &raw const (*((*tech).House).cast_const()),
                                            (*PlayerPtr_56_get_mut()),
                                        )
                                    }))
                                    && ((unsafe {
                                        Distance_52(
                                            (unsafe {
                                                ObjectClass::Center_Coord(&raw const (*(tech as *const ObjectClass)))
                                            }),
                                            center,
                                        )
                                    }) <= ((((*(unsafe {
                                        TechnoClass::Techno_Type_Class(
                                            &raw const (*(tech).cast_const()),
                                        )
                                    }))
                                    .SightRange)
                                        * (256))
                                        + (distance as i32)))
                                {
                                    (unsafe { ObjectClass::Look(&raw mut (*(tech as *mut ObjectClass))) });
                                }
                            }
                        } else {
                            if (*(*tech).House).IsHuman {
                                if (((*tech).House) == (house)) {
                                    if (unsafe {
                                        TechnoClass::Is_Discovered_By_Player(
                                            &raw const (*(tech).cast_const()),
                                            house,
                                        )
                                    }) && ((unsafe {
                                        Distance_52(
                                            (unsafe {
                                                ObjectClass::Center_Coord(&raw const (*(tech as *const ObjectClass)))
                                            }),
                                            center,
                                        )
                                    }) <= ((((*(unsafe {
                                        TechnoClass::Techno_Type_Class(
                                            &raw const (*(tech).cast_const()),
                                        )
                                    }))
                                    .SightRange)
                                        * (256))
                                        + (distance as i32)))
                                    {
                                        (unsafe { ObjectClass::Look(&raw mut (*(object as *mut ObjectClass))) });
                                    }
                                } else {
                                    if (((((unsafe { ObjectClass::What_Am_I(&raw const (*(tech as *const ObjectClass))) })
                                        as i32)
                                        == (RTTIType_RTTI_BUILDING as i32))
                                        && ((*Rule_92_get_mut())
                                        .IsAllyReveal))
                                        && (unsafe {
                                            HouseClass::Is_Ally_5(
                                                &raw const (*((*tech).House).cast_const()),
                                                house,
                                            )
                                        }))
                                        && ((unsafe {
                                            Distance_52(
                                                (unsafe {
                                                    ObjectClass::Center_Coord(&raw const (*(tech as *const ObjectClass)))
                                                }),
                                                center,
                                            )
                                        }) <= ((((*(unsafe {
                                            TechnoClass::Techno_Type_Class(
                                                &raw const (*(tech).cast_const()),
                                            )
                                        }))
                                        .SightRange)
                                            * (256))
                                            + (distance as i32)))
                                    {
                                        (unsafe { ObjectClass::Look(&raw mut (*(tech as *mut ObjectClass))) });
                                    }
                                }
                            }
                        }
                    }
                }
                index.postfix_inc();
            }
        }
    }
pub unsafe fn Flag_Cell(this: *mut Self, mut cell: i16) {
        (unsafe { MapClass::Flag_To_Redraw(this as *mut MapClass, false) });
        (*this).IsToRedraw = (true as u32);
        (*(unsafe {
            BooleanVectorClass::operator_index_8(
                &raw mut (*CellRedraw_122_get_mut()),
                (cell as i32),
            )
        })) = true;
    }
}
impl Default for DisplayClass {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
pub unsafe fn Copy_Name_79(mut dst: *mut c_char, mut src: *const c_char, mut cap: i32) {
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
struct Stub_MouseX_98_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_MouseX_98_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_MouseX_98_SyncCell<T> {}
unsafe impl<T> Send for Stub_MouseX_98_SyncCell<T> {}

unsafe fn __static_init_Stub_MouseX_98() -> Stub_MouseX_98_SyncCell<i32> {
    Stub_MouseX_98_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_MouseX_98: std::sync::OnceLock<Stub_MouseX_98_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_MouseX_98_get() -> &'static i32 {
    &Stub_MouseX_98.get_or_init(|| unsafe { __static_init_Stub_MouseX_98() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_MouseX_98_get_mut() -> &'static mut i32 {
    let cell = Stub_MouseX_98.get_or_init(|| unsafe { __static_init_Stub_MouseX_98() });
    &mut (*(cell as *const Stub_MouseX_98_SyncCell<i32> as *mut Stub_MouseX_98_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_MouseY_99_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_MouseY_99_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_MouseY_99_SyncCell<T> {}
unsafe impl<T> Send for Stub_MouseY_99_SyncCell<T> {}

unsafe fn __static_init_Stub_MouseY_99() -> Stub_MouseY_99_SyncCell<i32> {
    Stub_MouseY_99_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_MouseY_99: std::sync::OnceLock<Stub_MouseY_99_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_MouseY_99_get() -> &'static i32 {
    &Stub_MouseY_99.get_or_init(|| unsafe { __static_init_Stub_MouseY_99() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_MouseY_99_get_mut() -> &'static mut i32 {
    let cell = Stub_MouseY_99.get_or_init(|| unsafe { __static_init_Stub_MouseY_99() });
    &mut (*(cell as *const Stub_MouseY_99_SyncCell<i32> as *mut Stub_MouseY_99_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_ShiftDown_100_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_ShiftDown_100_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_ShiftDown_100_SyncCell<T> {}
unsafe impl<T> Send for Stub_ShiftDown_100_SyncCell<T> {}

unsafe fn __static_init_Stub_ShiftDown_100() -> Stub_ShiftDown_100_SyncCell<i32> {
    Stub_ShiftDown_100_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_ShiftDown_100: std::sync::OnceLock<Stub_ShiftDown_100_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_ShiftDown_100_get() -> &'static i32 {
    &Stub_ShiftDown_100.get_or_init(|| unsafe { __static_init_Stub_ShiftDown_100() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_ShiftDown_100_get_mut() -> &'static mut i32 {
    let cell = Stub_ShiftDown_100.get_or_init(|| unsafe { __static_init_Stub_ShiftDown_100() });
    &mut (*(cell as *const Stub_ShiftDown_100_SyncCell<i32> as *mut Stub_ShiftDown_100_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_TargetLegalFlag_101_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_TargetLegalFlag_101_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_TargetLegalFlag_101_SyncCell<T> {}
unsafe impl<T> Send for Stub_TargetLegalFlag_101_SyncCell<T> {}

unsafe fn __static_init_Stub_TargetLegalFlag_101() -> Stub_TargetLegalFlag_101_SyncCell<i32> {
    Stub_TargetLegalFlag_101_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_TargetLegalFlag_101: std::sync::OnceLock<Stub_TargetLegalFlag_101_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_TargetLegalFlag_101_get() -> &'static i32 {
    &Stub_TargetLegalFlag_101.get_or_init(|| unsafe { __static_init_Stub_TargetLegalFlag_101() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_TargetLegalFlag_101_get_mut() -> &'static mut i32 {
    let cell = Stub_TargetLegalFlag_101.get_or_init(|| unsafe { __static_init_Stub_TargetLegalFlag_101() });
    &mut (*(cell as *const Stub_TargetLegalFlag_101_SyncCell<i32> as *mut Stub_TargetLegalFlag_101_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_AsObjectPtr_102_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_AsObjectPtr_102_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_AsObjectPtr_102_SyncCell<T> {}
unsafe impl<T> Send for Stub_AsObjectPtr_102_SyncCell<T> {}

unsafe fn __static_init_Stub_AsObjectPtr_102() -> Stub_AsObjectPtr_102_SyncCell<*mut ObjectClass> {
    Stub_AsObjectPtr_102_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static Stub_AsObjectPtr_102: std::sync::OnceLock<Stub_AsObjectPtr_102_SyncCell<*mut ObjectClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_AsObjectPtr_102_get() -> &'static *mut ObjectClass {
    &Stub_AsObjectPtr_102.get_or_init(|| unsafe { __static_init_Stub_AsObjectPtr_102() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_AsObjectPtr_102_get_mut() -> &'static mut *mut ObjectClass {
    let cell = Stub_AsObjectPtr_102.get_or_init(|| unsafe { __static_init_Stub_AsObjectPtr_102() });
    &mut (*(cell as *const Stub_AsObjectPtr_102_SyncCell<*mut ObjectClass> as *mut Stub_AsObjectPtr_102_SyncCell<*mut ObjectClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_TypeInitCount_103_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_TypeInitCount_103_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_TypeInitCount_103_SyncCell<T> {}
unsafe impl<T> Send for Stub_TypeInitCount_103_SyncCell<T> {}

unsafe fn __static_init_Stub_TypeInitCount_103() -> Stub_TypeInitCount_103_SyncCell<i32> {
    Stub_TypeInitCount_103_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_TypeInitCount_103: std::sync::OnceLock<Stub_TypeInitCount_103_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_TypeInitCount_103_get() -> &'static i32 {
    &Stub_TypeInitCount_103.get_or_init(|| unsafe { __static_init_Stub_TypeInitCount_103() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_TypeInitCount_103_get_mut() -> &'static mut i32 {
    let cell = Stub_TypeInitCount_103.get_or_init(|| unsafe { __static_init_Stub_TypeInitCount_103() });
    &mut (*(cell as *const Stub_TypeInitCount_103_SyncCell<i32> as *mut Stub_TypeInitCount_103_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_TypeInitLast_125_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_TypeInitLast_125_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_TypeInitLast_125_SyncCell<T> {}
unsafe impl<T> Send for Stub_TypeInitLast_125_SyncCell<T> {}

unsafe fn __static_init_Stub_TypeInitLast_125() -> Stub_TypeInitLast_125_SyncCell<[i32; 16]> {
    Stub_TypeInitLast_125_SyncCell(unsafe {  [0_i32; 16] 
    })
}

/// The static, initialised exactly once.
pub static Stub_TypeInitLast_125: std::sync::OnceLock<Stub_TypeInitLast_125_SyncCell<[i32; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_TypeInitLast_125_get() -> &'static [i32; 16] {
    &Stub_TypeInitLast_125.get_or_init(|| unsafe { __static_init_Stub_TypeInitLast_125() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_TypeInitLast_125_get_mut() -> &'static mut [i32; 16] {
    let cell = Stub_TypeInitLast_125.get_or_init(|| unsafe { __static_init_Stub_TypeInitLast_125() });
    &mut (*(cell as *const Stub_TypeInitLast_125_SyncCell<[i32; 16]> as *mut Stub_TypeInitLast_125_SyncCell<[i32; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_HideMouseCount_126_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_HideMouseCount_126_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_HideMouseCount_126_SyncCell<T> {}
unsafe impl<T> Send for Stub_HideMouseCount_126_SyncCell<T> {}

unsafe fn __static_init_Stub_HideMouseCount_126() -> Stub_HideMouseCount_126_SyncCell<i32> {
    Stub_HideMouseCount_126_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_HideMouseCount_126: std::sync::OnceLock<Stub_HideMouseCount_126_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_HideMouseCount_126_get() -> &'static i32 {
    &Stub_HideMouseCount_126.get_or_init(|| unsafe { __static_init_Stub_HideMouseCount_126() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_HideMouseCount_126_get_mut() -> &'static mut i32 {
    let cell = Stub_HideMouseCount_126.get_or_init(|| unsafe { __static_init_Stub_HideMouseCount_126() });
    &mut (*(cell as *const Stub_HideMouseCount_126_SyncCell<i32> as *mut Stub_HideMouseCount_126_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_ShowMouseCount_127_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_ShowMouseCount_127_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_ShowMouseCount_127_SyncCell<T> {}
unsafe impl<T> Send for Stub_ShowMouseCount_127_SyncCell<T> {}

unsafe fn __static_init_Stub_ShowMouseCount_127() -> Stub_ShowMouseCount_127_SyncCell<i32> {
    Stub_ShowMouseCount_127_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_ShowMouseCount_127: std::sync::OnceLock<Stub_ShowMouseCount_127_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_ShowMouseCount_127_get() -> &'static i32 {
    &Stub_ShowMouseCount_127.get_or_init(|| unsafe { __static_init_Stub_ShowMouseCount_127() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_ShowMouseCount_127_get_mut() -> &'static mut i32 {
    let cell = Stub_ShowMouseCount_127.get_or_init(|| unsafe { __static_init_Stub_ShowMouseCount_127() });
    &mut (*(cell as *const Stub_ShowMouseCount_127_SyncCell<i32> as *mut Stub_ShowMouseCount_127_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SpeakCount_128_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SpeakCount_128_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SpeakCount_128_SyncCell<T> {}
unsafe impl<T> Send for Stub_SpeakCount_128_SyncCell<T> {}

unsafe fn __static_init_Stub_SpeakCount_128() -> Stub_SpeakCount_128_SyncCell<i32> {
    Stub_SpeakCount_128_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_SpeakCount_128: std::sync::OnceLock<Stub_SpeakCount_128_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SpeakCount_128_get() -> &'static i32 {
    &Stub_SpeakCount_128.get_or_init(|| unsafe { __static_init_Stub_SpeakCount_128() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SpeakCount_128_get_mut() -> &'static mut i32 {
    let cell = Stub_SpeakCount_128.get_or_init(|| unsafe { __static_init_Stub_SpeakCount_128() });
    &mut (*(cell as *const Stub_SpeakCount_128_SyncCell<i32> as *mut Stub_SpeakCount_128_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SpeakLast_129_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SpeakLast_129_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SpeakLast_129_SyncCell<T> {}
unsafe impl<T> Send for Stub_SpeakLast_129_SyncCell<T> {}

unsafe fn __static_init_Stub_SpeakLast_129() -> Stub_SpeakLast_129_SyncCell<i32> {
    Stub_SpeakLast_129_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_SpeakLast_129: std::sync::OnceLock<Stub_SpeakLast_129_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SpeakLast_129_get() -> &'static i32 {
    &Stub_SpeakLast_129.get_or_init(|| unsafe { __static_init_Stub_SpeakLast_129() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SpeakLast_129_get_mut() -> &'static mut i32 {
    let cell = Stub_SpeakLast_129.get_or_init(|| unsafe { __static_init_Stub_SpeakLast_129() });
    &mut (*(cell as *const Stub_SpeakLast_129_SyncCell<i32> as *mut Stub_SpeakLast_129_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_GlyphXCount_130_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_GlyphXCount_130_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_GlyphXCount_130_SyncCell<T> {}
unsafe impl<T> Send for Stub_GlyphXCount_130_SyncCell<T> {}

unsafe fn __static_init_Stub_GlyphXCount_130() -> Stub_GlyphXCount_130_SyncCell<i32> {
    Stub_GlyphXCount_130_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_GlyphXCount_130: std::sync::OnceLock<Stub_GlyphXCount_130_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_GlyphXCount_130_get() -> &'static i32 {
    &Stub_GlyphXCount_130.get_or_init(|| unsafe { __static_init_Stub_GlyphXCount_130() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_GlyphXCount_130_get_mut() -> &'static mut i32 {
    let cell = Stub_GlyphXCount_130.get_or_init(|| unsafe { __static_init_Stub_GlyphXCount_130() });
    &mut (*(cell as *const Stub_GlyphXCount_130_SyncCell<i32> as *mut Stub_GlyphXCount_130_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_GlyphXChecksum_131_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_GlyphXChecksum_131_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_GlyphXChecksum_131_SyncCell<T> {}
unsafe impl<T> Send for Stub_GlyphXChecksum_131_SyncCell<T> {}

unsafe fn __static_init_Stub_GlyphXChecksum_131() -> Stub_GlyphXChecksum_131_SyncCell<i32> {
    Stub_GlyphXChecksum_131_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_GlyphXChecksum_131: std::sync::OnceLock<Stub_GlyphXChecksum_131_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_GlyphXChecksum_131_get() -> &'static i32 {
    &Stub_GlyphXChecksum_131.get_or_init(|| unsafe { __static_init_Stub_GlyphXChecksum_131() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_GlyphXChecksum_131_get_mut() -> &'static mut i32 {
    let cell = Stub_GlyphXChecksum_131.get_or_init(|| unsafe { __static_init_Stub_GlyphXChecksum_131() });
    &mut (*(cell as *const Stub_GlyphXChecksum_131_SyncCell<i32> as *mut Stub_GlyphXChecksum_131_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_ChangeWindowCount_132_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_ChangeWindowCount_132_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_ChangeWindowCount_132_SyncCell<T> {}
unsafe impl<T> Send for Stub_ChangeWindowCount_132_SyncCell<T> {}

unsafe fn __static_init_Stub_ChangeWindowCount_132() -> Stub_ChangeWindowCount_132_SyncCell<i32> {
    Stub_ChangeWindowCount_132_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_ChangeWindowCount_132: std::sync::OnceLock<Stub_ChangeWindowCount_132_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_ChangeWindowCount_132_get() -> &'static i32 {
    &Stub_ChangeWindowCount_132.get_or_init(|| unsafe { __static_init_Stub_ChangeWindowCount_132() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_ChangeWindowCount_132_get_mut() -> &'static mut i32 {
    let cell = Stub_ChangeWindowCount_132.get_or_init(|| unsafe { __static_init_Stub_ChangeWindowCount_132() });
    &mut (*(cell as *const Stub_ChangeWindowCount_132_SyncCell<i32> as *mut Stub_ChangeWindowCount_132_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_ChangeWindowLast_133_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_ChangeWindowLast_133_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_ChangeWindowLast_133_SyncCell<T> {}
unsafe impl<T> Send for Stub_ChangeWindowLast_133_SyncCell<T> {}

unsafe fn __static_init_Stub_ChangeWindowLast_133() -> Stub_ChangeWindowLast_133_SyncCell<i32> {
    Stub_ChangeWindowLast_133_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_ChangeWindowLast_133: std::sync::OnceLock<Stub_ChangeWindowLast_133_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_ChangeWindowLast_133_get() -> &'static i32 {
    &Stub_ChangeWindowLast_133.get_or_init(|| unsafe { __static_init_Stub_ChangeWindowLast_133() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_ChangeWindowLast_133_get_mut() -> &'static mut i32 {
    let cell = Stub_ChangeWindowLast_133.get_or_init(|| unsafe { __static_init_Stub_ChangeWindowLast_133() });
    &mut (*(cell as *const Stub_ChangeWindowLast_133_SyncCell<i32> as *mut Stub_ChangeWindowLast_133_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_ResetTheaterCount_134_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_ResetTheaterCount_134_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_ResetTheaterCount_134_SyncCell<T> {}
unsafe impl<T> Send for Stub_ResetTheaterCount_134_SyncCell<T> {}

unsafe fn __static_init_Stub_ResetTheaterCount_134() -> Stub_ResetTheaterCount_134_SyncCell<i32> {
    Stub_ResetTheaterCount_134_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_ResetTheaterCount_134: std::sync::OnceLock<Stub_ResetTheaterCount_134_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_ResetTheaterCount_134_get() -> &'static i32 {
    &Stub_ResetTheaterCount_134.get_or_init(|| unsafe { __static_init_Stub_ResetTheaterCount_134() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_ResetTheaterCount_134_get_mut() -> &'static mut i32 {
    let cell = Stub_ResetTheaterCount_134.get_or_init(|| unsafe { __static_init_Stub_ResetTheaterCount_134() });
    &mut (*(cell as *const Stub_ResetTheaterCount_134_SyncCell<i32> as *mut Stub_ResetTheaterCount_134_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_PaletteBuildCount_135_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_PaletteBuildCount_135_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_PaletteBuildCount_135_SyncCell<T> {}
unsafe impl<T> Send for Stub_PaletteBuildCount_135_SyncCell<T> {}

unsafe fn __static_init_Stub_PaletteBuildCount_135() -> Stub_PaletteBuildCount_135_SyncCell<i32> {
    Stub_PaletteBuildCount_135_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_PaletteBuildCount_135: std::sync::OnceLock<Stub_PaletteBuildCount_135_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_PaletteBuildCount_135_get() -> &'static i32 {
    &Stub_PaletteBuildCount_135.get_or_init(|| unsafe { __static_init_Stub_PaletteBuildCount_135() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_PaletteBuildCount_135_get_mut() -> &'static mut i32 {
    let cell = Stub_PaletteBuildCount_135.get_or_init(|| unsafe { __static_init_Stub_PaletteBuildCount_135() });
    &mut (*(cell as *const Stub_PaletteBuildCount_135_SyncCell<i32> as *mut Stub_PaletteBuildCount_135_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_RetrieveCount_136_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_RetrieveCount_136_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_RetrieveCount_136_SyncCell<T> {}
unsafe impl<T> Send for Stub_RetrieveCount_136_SyncCell<T> {}

unsafe fn __static_init_Stub_RetrieveCount_136() -> Stub_RetrieveCount_136_SyncCell<i32> {
    Stub_RetrieveCount_136_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_RetrieveCount_136: std::sync::OnceLock<Stub_RetrieveCount_136_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_RetrieveCount_136_get() -> &'static i32 {
    &Stub_RetrieveCount_136.get_or_init(|| unsafe { __static_init_Stub_RetrieveCount_136() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_RetrieveCount_136_get_mut() -> &'static mut i32 {
    let cell = Stub_RetrieveCount_136.get_or_init(|| unsafe { __static_init_Stub_RetrieveCount_136() });
    &mut (*(cell as *const Stub_RetrieveCount_136_SyncCell<i32> as *mut Stub_RetrieveCount_136_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_LastRetrieveName_137_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_LastRetrieveName_137_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_LastRetrieveName_137_SyncCell<T> {}
unsafe impl<T> Send for Stub_LastRetrieveName_137_SyncCell<T> {}

unsafe fn __static_init_Stub_LastRetrieveName_137() -> Stub_LastRetrieveName_137_SyncCell<[c_char; 64]> {
    Stub_LastRetrieveName_137_SyncCell(unsafe {  [(0 as c_char); 64] 
    })
}

/// The static, initialised exactly once.
pub static Stub_LastRetrieveName_137: std::sync::OnceLock<Stub_LastRetrieveName_137_SyncCell<[c_char; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_LastRetrieveName_137_get() -> &'static [c_char; 64] {
    &Stub_LastRetrieveName_137.get_or_init(|| unsafe { __static_init_Stub_LastRetrieveName_137() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_LastRetrieveName_137_get_mut() -> &'static mut [c_char; 64] {
    let cell = Stub_LastRetrieveName_137.get_or_init(|| unsafe { __static_init_Stub_LastRetrieveName_137() });
    &mut (*(cell as *const Stub_LastRetrieveName_137_SyncCell<[c_char; 64]> as *mut Stub_LastRetrieveName_137_SyncCell<[c_char; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_LoadAllocCount_138_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_LoadAllocCount_138_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_LoadAllocCount_138_SyncCell<T> {}
unsafe impl<T> Send for Stub_LoadAllocCount_138_SyncCell<T> {}

unsafe fn __static_init_Stub_LoadAllocCount_138() -> Stub_LoadAllocCount_138_SyncCell<i32> {
    Stub_LoadAllocCount_138_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_LoadAllocCount_138: std::sync::OnceLock<Stub_LoadAllocCount_138_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_LoadAllocCount_138_get() -> &'static i32 {
    &Stub_LoadAllocCount_138.get_or_init(|| unsafe { __static_init_Stub_LoadAllocCount_138() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_LoadAllocCount_138_get_mut() -> &'static mut i32 {
    let cell = Stub_LoadAllocCount_138.get_or_init(|| unsafe { __static_init_Stub_LoadAllocCount_138() });
    &mut (*(cell as *const Stub_LoadAllocCount_138_SyncCell<i32> as *mut Stub_LoadAllocCount_138_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_FindOrMakeCount_139_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_FindOrMakeCount_139_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_FindOrMakeCount_139_SyncCell<T> {}
unsafe impl<T> Send for Stub_FindOrMakeCount_139_SyncCell<T> {}

unsafe fn __static_init_Stub_FindOrMakeCount_139() -> Stub_FindOrMakeCount_139_SyncCell<i32> {
    Stub_FindOrMakeCount_139_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_FindOrMakeCount_139: std::sync::OnceLock<Stub_FindOrMakeCount_139_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_FindOrMakeCount_139_get() -> &'static i32 {
    &Stub_FindOrMakeCount_139.get_or_init(|| unsafe { __static_init_Stub_FindOrMakeCount_139() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_FindOrMakeCount_139_get_mut() -> &'static mut i32 {
    let cell = Stub_FindOrMakeCount_139.get_or_init(|| unsafe { __static_init_Stub_FindOrMakeCount_139() });
    &mut (*(cell as *const Stub_FindOrMakeCount_139_SyncCell<i32> as *mut Stub_FindOrMakeCount_139_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_UnselectAllCount_140_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_UnselectAllCount_140_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_UnselectAllCount_140_SyncCell<T> {}
unsafe impl<T> Send for Stub_UnselectAllCount_140_SyncCell<T> {}

unsafe fn __static_init_Stub_UnselectAllCount_140() -> Stub_UnselectAllCount_140_SyncCell<i32> {
    Stub_UnselectAllCount_140_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_UnselectAllCount_140: std::sync::OnceLock<Stub_UnselectAllCount_140_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_UnselectAllCount_140_get() -> &'static i32 {
    &Stub_UnselectAllCount_140.get_or_init(|| unsafe { __static_init_Stub_UnselectAllCount_140() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_UnselectAllCount_140_get_mut() -> &'static mut i32 {
    let cell = Stub_UnselectAllCount_140.get_or_init(|| unsafe { __static_init_Stub_UnselectAllCount_140() });
    &mut (*(cell as *const Stub_UnselectAllCount_140_SyncCell<i32> as *mut Stub_UnselectAllCount_140_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_BenchCounts_141_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_BenchCounts_141_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_BenchCounts_141_SyncCell<T> {}
unsafe impl<T> Send for Stub_BenchCounts_141_SyncCell<T> {}

unsafe fn __static_init_Stub_BenchCounts_141() -> Stub_BenchCounts_141_SyncCell<[i32; 32]> {
    Stub_BenchCounts_141_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static Stub_BenchCounts_141: std::sync::OnceLock<Stub_BenchCounts_141_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_BenchCounts_141_get() -> &'static [i32; 32] {
    &Stub_BenchCounts_141.get_or_init(|| unsafe { __static_init_Stub_BenchCounts_141() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_BenchCounts_141_get_mut() -> &'static mut [i32; 32] {
    let cell = Stub_BenchCounts_141.get_or_init(|| unsafe { __static_init_Stub_BenchCounts_141() });
    &mut (*(cell as *const Stub_BenchCounts_141_SyncCell<[i32; 32]> as *mut Stub_BenchCounts_141_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_RandomIndex_142_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_RandomIndex_142_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_RandomIndex_142_SyncCell<T> {}
unsafe impl<T> Send for Stub_RandomIndex_142_SyncCell<T> {}

unsafe fn __static_init_Stub_RandomIndex_142() -> Stub_RandomIndex_142_SyncCell<i32> {
    Stub_RandomIndex_142_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_RandomIndex_142: std::sync::OnceLock<Stub_RandomIndex_142_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_RandomIndex_142_get() -> &'static i32 {
    &Stub_RandomIndex_142.get_or_init(|| unsafe { __static_init_Stub_RandomIndex_142() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_RandomIndex_142_get_mut() -> &'static mut i32 {
    let cell = Stub_RandomIndex_142.get_or_init(|| unsafe { __static_init_Stub_RandomIndex_142() });
    &mut (*(cell as *const Stub_RandomIndex_142_SyncCell<i32> as *mut Stub_RandomIndex_142_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_RandomValues_143_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_RandomValues_143_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_RandomValues_143_SyncCell<T> {}
unsafe impl<T> Send for Stub_RandomValues_143_SyncCell<T> {}

unsafe fn __static_init_Stub_RandomValues_143() -> Stub_RandomValues_143_SyncCell<[i32; 1024]> {
    Stub_RandomValues_143_SyncCell(unsafe {  [0_i32; 1024] 
    })
}

/// The static, initialised exactly once.
pub static Stub_RandomValues_143: std::sync::OnceLock<Stub_RandomValues_143_SyncCell<[i32; 1024]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_RandomValues_143_get() -> &'static [i32; 1024] {
    &Stub_RandomValues_143.get_or_init(|| unsafe { __static_init_Stub_RandomValues_143() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_RandomValues_143_get_mut() -> &'static mut [i32; 1024] {
    let cell = Stub_RandomValues_143.get_or_init(|| unsafe { __static_init_Stub_RandomValues_143() });
    &mut (*(cell as *const Stub_RandomValues_143_SyncCell<[i32; 1024]> as *mut Stub_RandomValues_143_SyncCell<[i32; 1024]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_RandomValueCount_144_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_RandomValueCount_144_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_RandomValueCount_144_SyncCell<T> {}
unsafe impl<T> Send for Stub_RandomValueCount_144_SyncCell<T> {}

unsafe fn __static_init_Stub_RandomValueCount_144() -> Stub_RandomValueCount_144_SyncCell<i32> {
    Stub_RandomValueCount_144_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_RandomValueCount_144: std::sync::OnceLock<Stub_RandomValueCount_144_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_RandomValueCount_144_get() -> &'static i32 {
    &Stub_RandomValueCount_144.get_or_init(|| unsafe { __static_init_Stub_RandomValueCount_144() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_RandomValueCount_144_get_mut() -> &'static mut i32 {
    let cell = Stub_RandomValueCount_144.get_or_init(|| unsafe { __static_init_Stub_RandomValueCount_144() });
    &mut (*(cell as *const Stub_RandomValueCount_144_SyncCell<i32> as *mut Stub_RandomValueCount_144_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_StringWidthPerChar_145_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_StringWidthPerChar_145_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_StringWidthPerChar_145_SyncCell<T> {}
unsafe impl<T> Send for Stub_StringWidthPerChar_145_SyncCell<T> {}

unsafe fn __static_init_Stub_StringWidthPerChar_145() -> Stub_StringWidthPerChar_145_SyncCell<i32> {
    Stub_StringWidthPerChar_145_SyncCell(unsafe {  8 
    })
}

/// The static, initialised exactly once.
pub static Stub_StringWidthPerChar_145: std::sync::OnceLock<Stub_StringWidthPerChar_145_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_StringWidthPerChar_145_get() -> &'static i32 {
    &Stub_StringWidthPerChar_145.get_or_init(|| unsafe { __static_init_Stub_StringWidthPerChar_145() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_StringWidthPerChar_145_get_mut() -> &'static mut i32 {
    let cell = Stub_StringWidthPerChar_145.get_or_init(|| unsafe { __static_init_Stub_StringWidthPerChar_145() });
    &mut (*(cell as *const Stub_StringWidthPerChar_145_SyncCell<i32> as *mut Stub_StringWidthPerChar_145_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_StringWidthOverride_146_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_StringWidthOverride_146_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_StringWidthOverride_146_SyncCell<T> {}
unsafe impl<T> Send for Stub_StringWidthOverride_146_SyncCell<T> {}

unsafe fn __static_init_Stub_StringWidthOverride_146() -> Stub_StringWidthOverride_146_SyncCell<i32> {
    Stub_StringWidthOverride_146_SyncCell(unsafe {  -1_i32 
    })
}

/// The static, initialised exactly once.
pub static Stub_StringWidthOverride_146: std::sync::OnceLock<Stub_StringWidthOverride_146_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_StringWidthOverride_146_get() -> &'static i32 {
    &Stub_StringWidthOverride_146.get_or_init(|| unsafe { __static_init_Stub_StringWidthOverride_146() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_StringWidthOverride_146_get_mut() -> &'static mut i32 {
    let cell = Stub_StringWidthOverride_146.get_or_init(|| unsafe { __static_init_Stub_StringWidthOverride_146() });
    &mut (*(cell as *const Stub_StringWidthOverride_146_SyncCell<i32> as *mut Stub_StringWidthOverride_146_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_DrawShapeCount_147_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_DrawShapeCount_147_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_DrawShapeCount_147_SyncCell<T> {}
unsafe impl<T> Send for Stub_DrawShapeCount_147_SyncCell<T> {}

unsafe fn __static_init_Stub_DrawShapeCount_147() -> Stub_DrawShapeCount_147_SyncCell<i32> {
    Stub_DrawShapeCount_147_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_DrawShapeCount_147: std::sync::OnceLock<Stub_DrawShapeCount_147_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_DrawShapeCount_147_get() -> &'static i32 {
    &Stub_DrawShapeCount_147.get_or_init(|| unsafe { __static_init_Stub_DrawShapeCount_147() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_DrawShapeCount_147_get_mut() -> &'static mut i32 {
    let cell = Stub_DrawShapeCount_147.get_or_init(|| unsafe { __static_init_Stub_DrawShapeCount_147() });
    &mut (*(cell as *const Stub_DrawShapeCount_147_SyncCell<i32> as *mut Stub_DrawShapeCount_147_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_DrawShapeLastNum_148_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_DrawShapeLastNum_148_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_DrawShapeLastNum_148_SyncCell<T> {}
unsafe impl<T> Send for Stub_DrawShapeLastNum_148_SyncCell<T> {}

unsafe fn __static_init_Stub_DrawShapeLastNum_148() -> Stub_DrawShapeLastNum_148_SyncCell<i32> {
    Stub_DrawShapeLastNum_148_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_DrawShapeLastNum_148: std::sync::OnceLock<Stub_DrawShapeLastNum_148_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_DrawShapeLastNum_148_get() -> &'static i32 {
    &Stub_DrawShapeLastNum_148.get_or_init(|| unsafe { __static_init_Stub_DrawShapeLastNum_148() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_DrawShapeLastNum_148_get_mut() -> &'static mut i32 {
    let cell = Stub_DrawShapeLastNum_148.get_or_init(|| unsafe { __static_init_Stub_DrawShapeLastNum_148() });
    &mut (*(cell as *const Stub_DrawShapeLastNum_148_SyncCell<i32> as *mut Stub_DrawShapeLastNum_148_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_DrawShapeLastX_149_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_DrawShapeLastX_149_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_DrawShapeLastX_149_SyncCell<T> {}
unsafe impl<T> Send for Stub_DrawShapeLastX_149_SyncCell<T> {}

unsafe fn __static_init_Stub_DrawShapeLastX_149() -> Stub_DrawShapeLastX_149_SyncCell<i32> {
    Stub_DrawShapeLastX_149_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_DrawShapeLastX_149: std::sync::OnceLock<Stub_DrawShapeLastX_149_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_DrawShapeLastX_149_get() -> &'static i32 {
    &Stub_DrawShapeLastX_149.get_or_init(|| unsafe { __static_init_Stub_DrawShapeLastX_149() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_DrawShapeLastX_149_get_mut() -> &'static mut i32 {
    let cell = Stub_DrawShapeLastX_149.get_or_init(|| unsafe { __static_init_Stub_DrawShapeLastX_149() });
    &mut (*(cell as *const Stub_DrawShapeLastX_149_SyncCell<i32> as *mut Stub_DrawShapeLastX_149_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_DrawShapeLastY_150_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_DrawShapeLastY_150_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_DrawShapeLastY_150_SyncCell<T> {}
unsafe impl<T> Send for Stub_DrawShapeLastY_150_SyncCell<T> {}

unsafe fn __static_init_Stub_DrawShapeLastY_150() -> Stub_DrawShapeLastY_150_SyncCell<i32> {
    Stub_DrawShapeLastY_150_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_DrawShapeLastY_150: std::sync::OnceLock<Stub_DrawShapeLastY_150_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_DrawShapeLastY_150_get() -> &'static i32 {
    &Stub_DrawShapeLastY_150.get_or_init(|| unsafe { __static_init_Stub_DrawShapeLastY_150() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_DrawShapeLastY_150_get_mut() -> &'static mut i32 {
    let cell = Stub_DrawShapeLastY_150.get_or_init(|| unsafe { __static_init_Stub_DrawShapeLastY_150() });
    &mut (*(cell as *const Stub_DrawShapeLastY_150_SyncCell<i32> as *mut Stub_DrawShapeLastY_150_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_DrawShapeLastWindow_151_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_DrawShapeLastWindow_151_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_DrawShapeLastWindow_151_SyncCell<T> {}
unsafe impl<T> Send for Stub_DrawShapeLastWindow_151_SyncCell<T> {}

unsafe fn __static_init_Stub_DrawShapeLastWindow_151() -> Stub_DrawShapeLastWindow_151_SyncCell<i32> {
    Stub_DrawShapeLastWindow_151_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_DrawShapeLastWindow_151: std::sync::OnceLock<Stub_DrawShapeLastWindow_151_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_DrawShapeLastWindow_151_get() -> &'static i32 {
    &Stub_DrawShapeLastWindow_151.get_or_init(|| unsafe { __static_init_Stub_DrawShapeLastWindow_151() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_DrawShapeLastWindow_151_get_mut() -> &'static mut i32 {
    let cell = Stub_DrawShapeLastWindow_151.get_or_init(|| unsafe { __static_init_Stub_DrawShapeLastWindow_151() });
    &mut (*(cell as *const Stub_DrawShapeLastWindow_151_SyncCell<i32> as *mut Stub_DrawShapeLastWindow_151_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_DrawShapeLastFlags_152_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_DrawShapeLastFlags_152_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_DrawShapeLastFlags_152_SyncCell<T> {}
unsafe impl<T> Send for Stub_DrawShapeLastFlags_152_SyncCell<T> {}

unsafe fn __static_init_Stub_DrawShapeLastFlags_152() -> Stub_DrawShapeLastFlags_152_SyncCell<i32> {
    Stub_DrawShapeLastFlags_152_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Stub_DrawShapeLastFlags_152: std::sync::OnceLock<Stub_DrawShapeLastFlags_152_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_DrawShapeLastFlags_152_get() -> &'static i32 {
    &Stub_DrawShapeLastFlags_152.get_or_init(|| unsafe { __static_init_Stub_DrawShapeLastFlags_152() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_DrawShapeLastFlags_152_get_mut() -> &'static mut i32 {
    let cell = Stub_DrawShapeLastFlags_152.get_or_init(|| unsafe { __static_init_Stub_DrawShapeLastFlags_152() });
    &mut (*(cell as *const Stub_DrawShapeLastFlags_152_SyncCell<i32> as *mut Stub_DrawShapeLastFlags_152_SyncCell<i32>)).0
}
pub unsafe fn Random_Pick_153(mut low: i32, mut high: i32) -> i32 {
    let mut value: i32 = low;
    if ((*Stub_RandomIndex_142_get_mut())
        < (*Stub_RandomValueCount_144_get_mut()))
    {
        value = (*Stub_RandomValues_143_get_mut())
            [((*Stub_RandomIndex_142_get_mut()).postfix_inc())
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
pub unsafe fn Stub_Set_Random_Values_154(mut values: *const i32, mut count: i32) {
    (*Stub_RandomValueCount_144_get_mut()) =
        if ((count) > (1024)) { 1024 } else { count };
    {
        let mut i: i32 = 0;
        'loop_: while ((i)
            < (*Stub_RandomValueCount_144_get_mut()))
        {
            'for_body: {
                (*Stub_RandomValues_143_get_mut())
                    [(i) as usize] = (*values.offset((i) as isize));
            }
            i.postfix_inc();
        }
    }
    (*Stub_RandomIndex_142_get_mut()) = 0;
}
pub unsafe fn Stub_Random_Queue_Count_155() -> i32 {
    return (*Stub_RandomValueCount_144_get_mut());
}
pub unsafe fn Confine_Rect_156(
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
pub unsafe fn Clip_Rect_157(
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
pub unsafe fn Move_Point_158(mut x: *mut i16, mut y: *mut i16, mut dir: DirType, mut distance: u16) {
    (*x) = ((((*x) as i32)
        + ((((((*CosTable_159_get_mut())[(dir as u8) as usize]
            as i8) as i32)
            * (distance as i32))
            * (2))
            / (256))) as i16);
    (*y) = ((((*y) as i32)
        - ((((((*SinTable_160_get_mut())[(dir as u8) as usize]
            as i8) as i32)
            * (distance as i32))
            * (2))
            / (256))) as i16);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CosTable_159_SyncCell<T>(T);
impl<T> std::ops::Deref for CosTable_159_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CosTable_159_SyncCell<T> {}
unsafe impl<T> Send for CosTable_159_SyncCell<T> {}

unsafe fn __static_init_CosTable_159() -> CosTable_159_SyncCell<[u8; 256]> {
    CosTable_159_SyncCell(unsafe { 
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
pub static CosTable_159: std::sync::OnceLock<CosTable_159_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CosTable_159_get() -> &'static [u8; 256] {
    &CosTable_159.get_or_init(|| unsafe { __static_init_CosTable_159() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CosTable_159_get_mut() -> &'static mut [u8; 256] {
    let cell = CosTable_159.get_or_init(|| unsafe { __static_init_CosTable_159() });
    &mut (*(cell as *const CosTable_159_SyncCell<[u8; 256]> as *mut CosTable_159_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SinTable_160_SyncCell<T>(T);
impl<T> std::ops::Deref for SinTable_160_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SinTable_160_SyncCell<T> {}
unsafe impl<T> Send for SinTable_160_SyncCell<T> {}

unsafe fn __static_init_SinTable_160() -> SinTable_160_SyncCell<[u8; 256]> {
    SinTable_160_SyncCell(unsafe { 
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
pub static SinTable_160: std::sync::OnceLock<SinTable_160_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SinTable_160_get() -> &'static [u8; 256] {
    &SinTable_160.get_or_init(|| unsafe { __static_init_SinTable_160() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SinTable_160_get_mut() -> &'static mut [u8; 256] {
    let cell = SinTable_160.get_or_init(|| unsafe { __static_init_SinTable_160() });
    &mut (*(cell as *const SinTable_160_SyncCell<[u8; 256]> as *mut SinTable_160_SyncCell<[u8; 256]>)).0
}
pub unsafe fn Coord_Move_161(mut start: u32, mut dir: DirType, mut distance: u16) -> u32 {
    let mut x: i16 = ((unsafe { Coord_X_31(start) }) as i16);
    let mut y: i16 = ((unsafe { Coord_Y_32(start) }) as i16);
    (unsafe { Move_Point_158(&mut x, &mut y, dir, distance) });
    return (unsafe { XY_Coord_30((x as u16), (y as u16)) });
}
pub unsafe fn String_Pixel_Width_162(mut text: *const c_char) -> i32 {
    if ((*Stub_StringWidthOverride_146_get_mut()) >= (0)) {
        return (*Stub_StringWidthOverride_146_get_mut());
    }
    if !(!(text).is_null()) {
        return 0;
    }
    let mut len: i32 = 0;
    'loop_: while ((*text.offset((len) as isize)) != 0) {
        len.postfix_inc();
    }
    return ((len) * (*Stub_StringWidthPerChar_145_get_mut()));
}
pub unsafe fn Get_Mouse_X_163() -> i32 {
    return (*Stub_MouseX_98_get_mut());
}
pub unsafe fn Get_Mouse_Y_164() -> i32 {
    return (*Stub_MouseY_99_get_mut());
}
pub unsafe fn Hide_Mouse_165() {
    (*Stub_HideMouseCount_126_get_mut()).postfix_inc();
}
pub unsafe fn Show_Mouse_166() {
    (*Stub_ShowMouseCount_127_get_mut()).postfix_inc();
}
pub unsafe fn BStart_167(mut bench: BenchType) {
    if ((bench as i32) >= (0)) && ((bench as i32) < (BenchType_BENCH_COUNT as i32)) {
        (*Stub_BenchCounts_141_get_mut())
            [(bench as i32) as usize]
            .postfix_inc();
    }
}
pub unsafe fn BEnd_168(mut bench: BenchType) {
    if ((bench as i32) >= (0)) && ((bench as i32) < (BenchType_BENCH_COUNT as i32)) {
        (*Stub_BenchCounts_141_get_mut())
            [(bench as i32) as usize]
            .postfix_inc();
    }
}
pub unsafe fn Speak_169(mut voc: i32) {
    (*Stub_SpeakCount_128_get_mut()).postfix_inc();
    (*Stub_SpeakLast_129_get_mut()) = (voc as i32);
}
pub unsafe fn GlyphX_Debug_Print_170(mut text: *const c_char) {
    (*Stub_GlyphXCount_130_get_mut()).postfix_inc();
    if !(text).is_null() {
        {
            let mut p: *const c_char = text;
            'loop_: while ((*p) != 0) {
                'for_body: {
                    (*Stub_GlyphXChecksum_131_get_mut()) =
                        (((*Stub_GlyphXChecksum_131_get_mut()) * (31))
                            + (((*p) as u8) as i32));
                }
                p.postfix_inc();
            }
        }
    }
}
pub unsafe fn DLL_Export_Get_Input_Key_State_171(mut key: KeyNumType) -> bool {
    return ((*Stub_ShiftDown_100_get_mut()) != (0));
}
pub unsafe fn As_Target_172(mut cell: i16) -> i32 {
    return (((1073741824_i64) + (((cell as u16) as i32) as i64)) as i32);
}
pub unsafe fn Target_Legal_173(mut target: i32) -> bool {
    return ((*Stub_TargetLegalFlag_101_get_mut()) != (0))
        && ((target) != (0));
}
pub unsafe fn TargetClass_174(mut object: *const ObjectClass) -> i32 {
    return if !(object).is_null() {
        (unsafe { ObjectClass::As_Target(&raw const (*(object as *const ObjectClass))) })
    } else {
        0
    };
}
pub unsafe fn CC_Draw_Shape_175(
    mut shapes: *const c_void,
    mut shapenum: i32,
    mut x: i32,
    mut y: i32,
    mut window: WindowNumberType,
    mut flags: i32,
    mut fading: *const c_void,
    mut ghost: *const c_void,
) {
    (*Stub_DrawShapeCount_147_get_mut()).postfix_inc();
    (*Stub_DrawShapeLastNum_148_get_mut()) = shapenum;
    (*Stub_DrawShapeLastX_149_get_mut()) = x;
    (*Stub_DrawShapeLastY_150_get_mut()) = y;
    (*Stub_DrawShapeLastWindow_151_get_mut()) =
        (window as i32);
    (*Stub_DrawShapeLastFlags_152_get_mut()) = flags;
}
pub unsafe fn Target_Legal_Object_176(mut object: *const ObjectClass) -> bool {
    return (!(object).is_null())
        && (unsafe {
            Target_Legal_173((unsafe { ObjectClass::As_Target(&raw const (*(object as *const ObjectClass))) }))
        });
}
pub unsafe fn As_Object_177(mut target: i32) -> *mut ObjectClass {
    if ((target) == (0)) {
        return std::ptr::null_mut();
    }
    return (*Stub_AsObjectPtr_102_get_mut());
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
                let mut __tmp_3 = {
                    ((*this)
                        .Buffer
                        .as_mut_ptr()
                        .offset(((*this).Length) as isize)
                        as *mut c_void)
                };
                let mut __tmp_4 = { (size as usize) };
                if __tmp_4 != 0 {
                    ::std::ptr::copy_nonoverlapping(source, __tmp_3, __tmp_4)
                }
                __tmp_3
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
                let mut __tmp_5 = {
                    ((*this).Buffer.as_mut_ptr().offset(((*this).Pos) as isize)
                        as *const c_void)
                };
                let mut __tmp_6 = { (n as usize) };
                if __tmp_6 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_5, dest, __tmp_6)
                }
                dest
            };
        }
        (*this).Pos += n;
        return n;
    }
}
pub unsafe fn Note_Type_Init_178(mut index: i32, mut theater: TheaterType) {
    (*Stub_TypeInitCount_103_get_mut()).postfix_inc();
    if ((index) >= (0)) && ((index) < (16)) {
        (*Stub_TypeInitLast_125_get_mut())[(index) as usize] =
            (theater as i32);
    }
}
impl BuildingTypeClass {
    pub unsafe fn Init(mut theater: TheaterType) {
        (unsafe { Note_Type_Init_178(0, theater) });
    }
}
impl UnitTypeClass {
    pub unsafe fn Init(mut theater: TheaterType) {
        (unsafe { Note_Type_Init_178(1, theater) });
    }
}
impl InfantryTypeClass {
    pub unsafe fn Init(mut theater: TheaterType) {
        (unsafe { Note_Type_Init_178(2, theater) });
    }
}
impl AircraftTypeClass {
    pub unsafe fn Init(mut theater: TheaterType) {
        (unsafe { Note_Type_Init_178(3, theater) });
    }
}
impl VesselTypeClass {
    pub unsafe fn Init(mut theater: TheaterType) {
        (unsafe { Note_Type_Init_178(4, theater) });
    }
}
impl TerrainTypeClass {
    pub unsafe fn Init(mut theater: TheaterType) {
        (unsafe { Note_Type_Init_178(5, theater) });
    }
}
impl BulletTypeClass {
    pub unsafe fn Init(mut theater: TheaterType) {
        (unsafe { Note_Type_Init_178(6, theater) });
    }
}
impl AnimTypeClass {
    pub unsafe fn Init(mut theater: TheaterType) {
        (unsafe { Note_Type_Init_178(7, theater) });
    }
}
impl TemplateTypeClass {
pub unsafe fn Init(mut theater: TheaterType) {
        (unsafe { Note_Type_Init_178(8, theater) });
    }
pub unsafe fn As_Reference(mut type_: TemplateType) -> *const TemplateTypeClass {
        return &(*TemplateStubTable_179_get_mut())
            [((type_ as u32) & (511_u32)) as usize];
    }
}
impl OverlayTypeClass {
pub unsafe fn Init(mut theater: TheaterType) {
        (unsafe { Note_Type_Init_178(9, theater) });
    }
pub unsafe fn As_Reference(mut type_: OverlayType) -> *const OverlayTypeClass {
        return &(*OverlayStubTable_180_get_mut())
            [(((type_ as i32) + (1)) & (63)) as usize];
    }
}
impl SmudgeTypeClass {
pub unsafe fn Init(mut theater: TheaterType) {
        (unsafe { Note_Type_Init_178(10, theater) });
    }
pub unsafe fn As_Reference(mut type_: SmudgeType) -> *const SmudgeTypeClass {
        return &(*SmudgeStubTable_181_get_mut())
            [(((type_ as i32) + (1)) & (63)) as usize];
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TemplateStubTable_179_SyncCell<T>(T);
impl<T> std::ops::Deref for TemplateStubTable_179_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TemplateStubTable_179_SyncCell<T> {}
unsafe impl<T> Send for TemplateStubTable_179_SyncCell<T> {}

unsafe fn __static_init_TemplateStubTable_179() -> TemplateStubTable_179_SyncCell<[TemplateTypeClass; 512]> {
    TemplateStubTable_179_SyncCell(unsafe { 
        std::array::from_fn::<_, 512, _>(|_| {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static TemplateStubTable_179: std::sync::OnceLock<TemplateStubTable_179_SyncCell<[TemplateTypeClass; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TemplateStubTable_179_get() -> &'static [TemplateTypeClass; 512] {
    &TemplateStubTable_179.get_or_init(|| unsafe { __static_init_TemplateStubTable_179() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TemplateStubTable_179_get_mut() -> &'static mut [TemplateTypeClass; 512] {
    let cell = TemplateStubTable_179.get_or_init(|| unsafe { __static_init_TemplateStubTable_179() });
    &mut (*(cell as *const TemplateStubTable_179_SyncCell<[TemplateTypeClass; 512]> as *mut TemplateStubTable_179_SyncCell<[TemplateTypeClass; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OverlayStubTable_180_SyncCell<T>(T);
impl<T> std::ops::Deref for OverlayStubTable_180_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OverlayStubTable_180_SyncCell<T> {}
unsafe impl<T> Send for OverlayStubTable_180_SyncCell<T> {}

unsafe fn __static_init_OverlayStubTable_180() -> OverlayStubTable_180_SyncCell<[OverlayTypeClass; 64]> {
    OverlayStubTable_180_SyncCell(unsafe { 
        std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static OverlayStubTable_180: std::sync::OnceLock<OverlayStubTable_180_SyncCell<[OverlayTypeClass; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OverlayStubTable_180_get() -> &'static [OverlayTypeClass; 64] {
    &OverlayStubTable_180.get_or_init(|| unsafe { __static_init_OverlayStubTable_180() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OverlayStubTable_180_get_mut() -> &'static mut [OverlayTypeClass; 64] {
    let cell = OverlayStubTable_180.get_or_init(|| unsafe { __static_init_OverlayStubTable_180() });
    &mut (*(cell as *const OverlayStubTable_180_SyncCell<[OverlayTypeClass; 64]> as *mut OverlayStubTable_180_SyncCell<[OverlayTypeClass; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SmudgeStubTable_181_SyncCell<T>(T);
impl<T> std::ops::Deref for SmudgeStubTable_181_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SmudgeStubTable_181_SyncCell<T> {}
unsafe impl<T> Send for SmudgeStubTable_181_SyncCell<T> {}

unsafe fn __static_init_SmudgeStubTable_181() -> SmudgeStubTable_181_SyncCell<[SmudgeTypeClass; 64]> {
    SmudgeStubTable_181_SyncCell(unsafe { 
        std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: SmudgeTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static SmudgeStubTable_181: std::sync::OnceLock<SmudgeStubTable_181_SyncCell<[SmudgeTypeClass; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SmudgeStubTable_181_get() -> &'static [SmudgeTypeClass; 64] {
    &SmudgeStubTable_181.get_or_init(|| unsafe { __static_init_SmudgeStubTable_181() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SmudgeStubTable_181_get_mut() -> &'static mut [SmudgeTypeClass; 64] {
    let cell = SmudgeStubTable_181.get_or_init(|| unsafe { __static_init_SmudgeStubTable_181() });
    &mut (*(cell as *const SmudgeStubTable_181_SyncCell<[SmudgeTypeClass; 64]> as *mut SmudgeStubTable_181_SyncCell<[SmudgeTypeClass; 64]>)).0
}

pub unsafe fn Stub_Set_Smudge_Bib_182(mut type_: i32, mut bib: i32) {
    (*SmudgeStubTable_181_get_mut())
        [(((type_) + (1)) & (63)) as usize]
        .IsBib = ((bib) != (0));
}
pub unsafe fn Stub_Set_Overlay_Wall_183(mut type_: i32, mut wall: i32) {
    (*OverlayStubTable_180_get_mut())
        [(((type_) + (1)) & (63)) as usize]
        .IsWall = ((wall) != (0));
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseTypeTable_55_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseTypeTable_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseTypeTable_55_SyncCell<T> {}
unsafe impl<T> Send for HouseTypeTable_55_SyncCell<T> {}

unsafe fn __static_init_HouseTypeTable_55() -> HouseTypeTable_55_SyncCell<[HouseTypeClass; 32]> {
    HouseTypeTable_55_SyncCell(unsafe { 
        std::array::from_fn::<_, 32, _>(|_| {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static HouseTypeTable_55: std::sync::OnceLock<HouseTypeTable_55_SyncCell<[HouseTypeClass; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseTypeTable_55_get() -> &'static [HouseTypeClass; 32] {
    &HouseTypeTable_55.get_or_init(|| unsafe { __static_init_HouseTypeTable_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseTypeTable_55_get_mut() -> &'static mut [HouseTypeClass; 32] {
    let cell = HouseTypeTable_55.get_or_init(|| unsafe { __static_init_HouseTypeTable_55() });
    &mut (*(cell as *const HouseTypeTable_55_SyncCell<[HouseTypeClass; 32]> as *mut HouseTypeTable_55_SyncCell<[HouseTypeClass; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseTable_184_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseTable_184_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseTable_184_SyncCell<T> {}
unsafe impl<T> Send for HouseTable_184_SyncCell<T> {}

unsafe fn __static_init_HouseTable_184() -> HouseTable_184_SyncCell<[HouseClass; 32]> {
    HouseTable_184_SyncCell(unsafe { 
        std::array::from_fn::<_, 32, _>(|_| {
            let mut __v: HouseClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static HouseTable_184: std::sync::OnceLock<HouseTable_184_SyncCell<[HouseClass; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseTable_184_get() -> &'static [HouseClass; 32] {
    &HouseTable_184.get_or_init(|| unsafe { __static_init_HouseTable_184() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseTable_184_get_mut() -> &'static mut [HouseClass; 32] {
    let cell = HouseTable_184.get_or_init(|| unsafe { __static_init_HouseTable_184() });
    &mut (*(cell as *const HouseTable_184_SyncCell<[HouseClass; 32]> as *mut HouseTable_184_SyncCell<[HouseClass; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseInitFlag_185_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseInitFlag_185_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseInitFlag_185_SyncCell<T> {}
unsafe impl<T> Send for HouseInitFlag_185_SyncCell<T> {}

unsafe fn __static_init_HouseInitFlag_185() -> HouseInitFlag_185_SyncCell<[bool; 32]> {
    HouseInitFlag_185_SyncCell(unsafe {  [false; 32] 
    })
}

/// The static, initialised exactly once.
pub static HouseInitFlag_185: std::sync::OnceLock<HouseInitFlag_185_SyncCell<[bool; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseInitFlag_185_get() -> &'static [bool; 32] {
    &HouseInitFlag_185.get_or_init(|| unsafe { __static_init_HouseInitFlag_185() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseInitFlag_185_get_mut() -> &'static mut [bool; 32] {
    let cell = HouseInitFlag_185.get_or_init(|| unsafe { __static_init_HouseInitFlag_185() });
    &mut (*(cell as *const HouseInitFlag_185_SyncCell<[bool; 32]> as *mut HouseInitFlag_185_SyncCell<[bool; 32]>)).0
}
impl HouseClass {
pub unsafe fn Stub_Set_House(this: *mut Self, mut house: HousesType) {
        let mut idx: i32 = ((house as i32) + (1));
        if ((idx) < (0)) || ((idx) >= (32)) {
            idx = 0;
        }
        (*this).Class = (&mut (*HouseTypeTable_55_get_mut())
            [(idx) as usize] as *mut HouseTypeClass);
        (*HouseTypeTable_55_get_mut())[(idx) as usize].House =
            house;
        (*this).Id = idx;
    }
pub unsafe fn Stub_Make_House(mut house: HousesType) -> *mut HouseClass {
        let mut idx: i32 = ((house as i32) + (1));
        if ((idx) < (0)) || ((idx) >= (32)) {
            return std::ptr::null_mut();
        }
        if !((*HouseInitFlag_185_get_mut())[(idx) as usize]) {
            (unsafe {
                HouseClass::Stub_Set_House(
                    &raw mut (*HouseTable_184_get_mut())
                        [(idx) as usize],
                    house,
                )
            });
            (*HouseInitFlag_185_get_mut())[(idx) as usize] =
                true;
        }
        return (&mut (*HouseTable_184_get_mut())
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
struct PlayerPtr_56_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerPtr_56_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerPtr_56_SyncCell<T> {}
unsafe impl<T> Send for PlayerPtr_56_SyncCell<T> {}

unsafe fn __static_init_PlayerPtr_56() -> PlayerPtr_56_SyncCell<*mut HouseClass> {
    PlayerPtr_56_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static PlayerPtr_56: std::sync::OnceLock<PlayerPtr_56_SyncCell<*mut HouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_56_get() -> &'static *mut HouseClass {
    &PlayerPtr_56.get_or_init(|| unsafe { __static_init_PlayerPtr_56() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_56_get_mut() -> &'static mut *mut HouseClass {
    let cell = PlayerPtr_56.get_or_init(|| unsafe { __static_init_PlayerPtr_56() });
    &mut (*(cell as *const PlayerPtr_56_SyncCell<*mut HouseClass> as *mut PlayerPtr_56_SyncCell<*mut HouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DummyType_186_SyncCell<T>(T);
impl<T> std::ops::Deref for DummyType_186_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DummyType_186_SyncCell<T> {}
unsafe impl<T> Send for DummyType_186_SyncCell<T> {}

unsafe fn __static_init_DummyType_186() -> DummyType_186_SyncCell<ObjectTypeClass> {
    DummyType_186_SyncCell(unsafe { 
        {
            let mut __v: ObjectTypeClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static DummyType_186: std::sync::OnceLock<DummyType_186_SyncCell<ObjectTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DummyType_186_get() -> &'static ObjectTypeClass {
    &DummyType_186.get_or_init(|| unsafe { __static_init_DummyType_186() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DummyType_186_get_mut() -> &'static mut ObjectTypeClass {
    let cell = DummyType_186.get_or_init(|| unsafe { __static_init_DummyType_186() });
    &mut (*(cell as *const DummyType_186_SyncCell<ObjectTypeClass> as *mut DummyType_186_SyncCell<ObjectTypeClass>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Infantry_57_SyncCell<T>(T);
impl<T> std::ops::Deref for Infantry_57_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Infantry_57_SyncCell<T> {}
unsafe impl<T> Send for Infantry_57_SyncCell<T> {}

unsafe fn __static_init_Infantry_57() -> Infantry_57_SyncCell<TypedPtrList_InfantryClass_> {
    Infantry_57_SyncCell(unsafe { 
        {
            let mut __v: TypedPtrList_InfantryClass_ = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Infantry_57: std::sync::OnceLock<Infantry_57_SyncCell<TypedPtrList_InfantryClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Infantry_57_get() -> &'static TypedPtrList_InfantryClass_ {
    &Infantry_57.get_or_init(|| unsafe { __static_init_Infantry_57() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Infantry_57_get_mut() -> &'static mut TypedPtrList_InfantryClass_ {
    let cell = Infantry_57.get_or_init(|| unsafe { __static_init_Infantry_57() });
    &mut (*(cell as *const Infantry_57_SyncCell<TypedPtrList_InfantryClass_> as *mut Infantry_57_SyncCell<TypedPtrList_InfantryClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Units_58_SyncCell<T>(T);
impl<T> std::ops::Deref for Units_58_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Units_58_SyncCell<T> {}
unsafe impl<T> Send for Units_58_SyncCell<T> {}

unsafe fn __static_init_Units_58() -> Units_58_SyncCell<TypedPtrList_UnitClass_> {
    Units_58_SyncCell(unsafe { 
        {
            let mut __v: TypedPtrList_UnitClass_ = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Units_58: std::sync::OnceLock<Units_58_SyncCell<TypedPtrList_UnitClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Units_58_get() -> &'static TypedPtrList_UnitClass_ {
    &Units_58.get_or_init(|| unsafe { __static_init_Units_58() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Units_58_get_mut() -> &'static mut TypedPtrList_UnitClass_ {
    let cell = Units_58.get_or_init(|| unsafe { __static_init_Units_58() });
    &mut (*(cell as *const Units_58_SyncCell<TypedPtrList_UnitClass_> as *mut Units_58_SyncCell<TypedPtrList_UnitClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Buildings_59_SyncCell<T>(T);
impl<T> std::ops::Deref for Buildings_59_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Buildings_59_SyncCell<T> {}
unsafe impl<T> Send for Buildings_59_SyncCell<T> {}

unsafe fn __static_init_Buildings_59() -> Buildings_59_SyncCell<TypedPtrList_BuildingClass_> {
    Buildings_59_SyncCell(unsafe { 
        {
            let mut __v: TypedPtrList_BuildingClass_ = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Buildings_59: std::sync::OnceLock<Buildings_59_SyncCell<TypedPtrList_BuildingClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Buildings_59_get() -> &'static TypedPtrList_BuildingClass_ {
    &Buildings_59.get_or_init(|| unsafe { __static_init_Buildings_59() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Buildings_59_get_mut() -> &'static mut TypedPtrList_BuildingClass_ {
    let cell = Buildings_59.get_or_init(|| unsafe { __static_init_Buildings_59() });
    &mut (*(cell as *const Buildings_59_SyncCell<TypedPtrList_BuildingClass_> as *mut Buildings_59_SyncCell<TypedPtrList_BuildingClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Vessels_60_SyncCell<T>(T);
impl<T> std::ops::Deref for Vessels_60_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Vessels_60_SyncCell<T> {}
unsafe impl<T> Send for Vessels_60_SyncCell<T> {}

unsafe fn __static_init_Vessels_60() -> Vessels_60_SyncCell<TypedPtrList_VesselClass_> {
    Vessels_60_SyncCell(unsafe { 
        {
            let mut __v: TypedPtrList_VesselClass_ = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Vessels_60: std::sync::OnceLock<Vessels_60_SyncCell<TypedPtrList_VesselClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Vessels_60_get() -> &'static TypedPtrList_VesselClass_ {
    &Vessels_60.get_or_init(|| unsafe { __static_init_Vessels_60() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Vessels_60_get_mut() -> &'static mut TypedPtrList_VesselClass_ {
    let cell = Vessels_60.get_or_init(|| unsafe { __static_init_Vessels_60() });
    &mut (*(cell as *const Vessels_60_SyncCell<TypedPtrList_VesselClass_> as *mut Vessels_60_SyncCell<TypedPtrList_VesselClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Aircraft_61_SyncCell<T>(T);
impl<T> std::ops::Deref for Aircraft_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Aircraft_61_SyncCell<T> {}
unsafe impl<T> Send for Aircraft_61_SyncCell<T> {}

unsafe fn __static_init_Aircraft_61() -> Aircraft_61_SyncCell<TypedPtrList_AircraftClass_> {
    Aircraft_61_SyncCell(unsafe { 
        {
            let mut __v: TypedPtrList_AircraftClass_ = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Aircraft_61: std::sync::OnceLock<Aircraft_61_SyncCell<TypedPtrList_AircraftClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Aircraft_61_get() -> &'static TypedPtrList_AircraftClass_ {
    &Aircraft_61.get_or_init(|| unsafe { __static_init_Aircraft_61() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Aircraft_61_get_mut() -> &'static mut TypedPtrList_AircraftClass_ {
    let cell = Aircraft_61.get_or_init(|| unsafe { __static_init_Aircraft_61() });
    &mut (*(cell as *const Aircraft_61_SyncCell<TypedPtrList_AircraftClass_> as *mut Aircraft_61_SyncCell<TypedPtrList_AircraftClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Logic_62_SyncCell<T>(T);
impl<T> std::ops::Deref for Logic_62_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Logic_62_SyncCell<T> {}
unsafe impl<T> Send for Logic_62_SyncCell<T> {}

unsafe fn __static_init_Logic_62() -> Logic_62_SyncCell<LogicClass> {
    Logic_62_SyncCell(unsafe {  <LogicClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static Logic_62: std::sync::OnceLock<Logic_62_SyncCell<LogicClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Logic_62_get() -> &'static LogicClass {
    &Logic_62.get_or_init(|| unsafe { __static_init_Logic_62() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Logic_62_get_mut() -> &'static mut LogicClass {
    let cell = Logic_62.get_or_init(|| unsafe { __static_init_Logic_62() });
    &mut (*(cell as *const Logic_62_SyncCell<LogicClass> as *mut Logic_62_SyncCell<LogicClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CurrentObject_63_SyncCell<T>(T);
impl<T> std::ops::Deref for CurrentObject_63_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CurrentObject_63_SyncCell<T> {}
unsafe impl<T> Send for CurrentObject_63_SyncCell<T> {}

unsafe fn __static_init_CurrentObject_63() -> CurrentObject_63_SyncCell<DynamicVectorArrayClass_ObjectClass_ptr__20__0_,> {
    CurrentObject_63_SyncCell(unsafe { 
    {
        let mut __v: DynamicVectorArrayClass_ObjectClass_ptr__20__0_ =
            std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static CurrentObject_63: std::sync::OnceLock<CurrentObject_63_SyncCell<DynamicVectorArrayClass_ObjectClass_ptr__20__0_,>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CurrentObject_63_get() -> &'static DynamicVectorArrayClass_ObjectClass_ptr__20__0_ {
    &CurrentObject_63.get_or_init(|| unsafe { __static_init_CurrentObject_63() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CurrentObject_63_get_mut() -> &'static mut DynamicVectorArrayClass_ObjectClass_ptr__20__0_ {
    let cell = CurrentObject_63.get_or_init(|| unsafe { __static_init_CurrentObject_63() });
    &mut (*(cell as *const CurrentObject_63_SyncCell<DynamicVectorArrayClass_ObjectClass_ptr__20__0_,> as *mut CurrentObject_63_SyncCell<DynamicVectorArrayClass_ObjectClass_ptr__20__0_,>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AllowVoice_64_SyncCell<T>(T);
impl<T> std::ops::Deref for AllowVoice_64_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AllowVoice_64_SyncCell<T> {}
unsafe impl<T> Send for AllowVoice_64_SyncCell<T> {}

unsafe fn __static_init_AllowVoice_64() -> AllowVoice_64_SyncCell<bool> {
    AllowVoice_64_SyncCell(unsafe {  true 
    })
}

/// The static, initialised exactly once.
pub static AllowVoice_64: std::sync::OnceLock<AllowVoice_64_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AllowVoice_64_get() -> &'static bool {
    &AllowVoice_64.get_or_init(|| unsafe { __static_init_AllowVoice_64() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AllowVoice_64_get_mut() -> &'static mut bool {
    let cell = AllowVoice_64.get_or_init(|| unsafe { __static_init_AllowVoice_64() });
    &mut (*(cell as *const AllowVoice_64_SyncCell<bool> as *mut AllowVoice_64_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FormMove_65_SyncCell<T>(T);
impl<T> std::ops::Deref for FormMove_65_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FormMove_65_SyncCell<T> {}
unsafe impl<T> Send for FormMove_65_SyncCell<T> {}

unsafe fn __static_init_FormMove_65() -> FormMove_65_SyncCell<bool> {
    FormMove_65_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static FormMove_65: std::sync::OnceLock<FormMove_65_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FormMove_65_get() -> &'static bool {
    &FormMove_65.get_or_init(|| unsafe { __static_init_FormMove_65() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FormMove_65_get_mut() -> &'static mut bool {
    let cell = FormMove_65.get_or_init(|| unsafe { __static_init_FormMove_65() });
    &mut (*(cell as *const FormMove_65_SyncCell<bool> as *mut FormMove_65_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FormSpeed_66_SyncCell<T>(T);
impl<T> std::ops::Deref for FormSpeed_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FormSpeed_66_SyncCell<T> {}
unsafe impl<T> Send for FormSpeed_66_SyncCell<T> {}

unsafe fn __static_init_FormSpeed_66() -> FormSpeed_66_SyncCell<SpeedType> {
    FormSpeed_66_SyncCell(unsafe {  SpeedType_SPEED_WHEEL 
    })
}

/// The static, initialised exactly once.
pub static FormSpeed_66: std::sync::OnceLock<FormSpeed_66_SyncCell<SpeedType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FormSpeed_66_get() -> &'static SpeedType {
    &FormSpeed_66.get_or_init(|| unsafe { __static_init_FormSpeed_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FormSpeed_66_get_mut() -> &'static mut SpeedType {
    let cell = FormSpeed_66.get_or_init(|| unsafe { __static_init_FormSpeed_66() });
    &mut (*(cell as *const FormSpeed_66_SyncCell<SpeedType> as *mut FormSpeed_66_SyncCell<SpeedType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FormMaxSpeed_67_SyncCell<T>(T);
impl<T> std::ops::Deref for FormMaxSpeed_67_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FormMaxSpeed_67_SyncCell<T> {}
unsafe impl<T> Send for FormMaxSpeed_67_SyncCell<T> {}

unsafe fn __static_init_FormMaxSpeed_67() -> FormMaxSpeed_67_SyncCell<MPHType> {
    FormMaxSpeed_67_SyncCell(unsafe {  MPHType_MPH_LIGHT_SPEED 
    })
}

/// The static, initialised exactly once.
pub static FormMaxSpeed_67: std::sync::OnceLock<FormMaxSpeed_67_SyncCell<MPHType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FormMaxSpeed_67_get() -> &'static MPHType {
    &FormMaxSpeed_67.get_or_init(|| unsafe { __static_init_FormMaxSpeed_67() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FormMaxSpeed_67_get_mut() -> &'static mut MPHType {
    let cell = FormMaxSpeed_67.get_or_init(|| unsafe { __static_init_FormMaxSpeed_67() });
    &mut (*(cell as *const FormMaxSpeed_67_SyncCell<MPHType> as *mut FormMaxSpeed_67_SyncCell<MPHType>)).0
}
pub unsafe fn Unselect_All_187() -> bool {
    (*Stub_UnselectAllCount_140_get_mut()).postfix_inc();
    'loop_: while ((unsafe {
        DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
            &raw const (*CurrentObject_63_get_mut()),
        )
    }) > (0))
    {
        let mut obj: *mut ObjectClass = (*(unsafe {
            DynamicVectorArrayClass_ObjectClass_ptr__20__0_::operator_index_5(
                &raw mut (*CurrentObject_63_get_mut()),
                0_u32,
            )
        }));
        let mut before: i32 = (unsafe {
            DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                &raw const (*CurrentObject_63_get_mut()),
            )
        });
        (unsafe { ObjectClass::Unselect(&raw mut (*(obj as *mut ObjectClass))) });
        if ((unsafe {
            DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                &raw const (*CurrentObject_63_get_mut()),
            )
        }) >= (before))
        {
            break;
        }
    }
    return true;
}
pub unsafe fn Unselect_All_Except_188(mut except: *mut ObjectClass) -> bool {
    (*Stub_UnselectAllCount_140_get_mut()).postfix_inc();
    {
        let mut i: i32 = ((unsafe {
            DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                &raw const (*CurrentObject_63_get_mut()),
            )
        }) - (1));
        'loop_: while ((i) >= (0)) {
            'for_body: {
                let mut obj: *mut ObjectClass = (*(unsafe {
                    DynamicVectorArrayClass_ObjectClass_ptr__20__0_::operator_index_5(
                        &raw mut (*CurrentObject_63_get_mut()),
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
struct TriggerPool_189_SyncCell<T>(T);
impl<T> std::ops::Deref for TriggerPool_189_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TriggerPool_189_SyncCell<T> {}
unsafe impl<T> Send for TriggerPool_189_SyncCell<T> {}

unsafe fn __static_init_TriggerPool_189() -> TriggerPool_189_SyncCell<[TriggerClass; 64]> {
    TriggerPool_189_SyncCell(unsafe { 
        std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: TriggerClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static TriggerPool_189: std::sync::OnceLock<TriggerPool_189_SyncCell<[TriggerClass; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TriggerPool_189_get() -> &'static [TriggerClass; 64] {
    &TriggerPool_189.get_or_init(|| unsafe { __static_init_TriggerPool_189() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TriggerPool_189_get_mut() -> &'static mut [TriggerClass; 64] {
    let cell = TriggerPool_189.get_or_init(|| unsafe { __static_init_TriggerPool_189() });
    &mut (*(cell as *const TriggerPool_189_SyncCell<[TriggerClass; 64]> as *mut TriggerPool_189_SyncCell<[TriggerClass; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TriggerPoolCount_190_SyncCell<T>(T);
impl<T> std::ops::Deref for TriggerPoolCount_190_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TriggerPoolCount_190_SyncCell<T> {}
unsafe impl<T> Send for TriggerPoolCount_190_SyncCell<T> {}

unsafe fn __static_init_TriggerPoolCount_190() -> TriggerPoolCount_190_SyncCell<i32> {
    TriggerPoolCount_190_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static TriggerPoolCount_190: std::sync::OnceLock<TriggerPoolCount_190_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TriggerPoolCount_190_get() -> &'static i32 {
    &TriggerPoolCount_190.get_or_init(|| unsafe { __static_init_TriggerPoolCount_190() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TriggerPoolCount_190_get_mut() -> &'static mut i32 {
    let cell = TriggerPoolCount_190.get_or_init(|| unsafe { __static_init_TriggerPoolCount_190() });
    &mut (*(cell as *const TriggerPoolCount_190_SyncCell<i32> as *mut TriggerPoolCount_190_SyncCell<i32>)).0
}
pub unsafe fn Find_Or_Make_191(mut type_: *mut TriggerTypeClass) -> *mut TriggerClass {
    (*Stub_FindOrMakeCount_139_get_mut()).postfix_inc();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*TriggerPoolCount_190_get_mut()))
        {
            'for_body: {
                if (((*TriggerPool_189_get_mut())
                    [(i) as usize]
                    .Class)
                    == (type_))
                {
                    return (&mut (*TriggerPool_189_get_mut())
                        [(i) as usize] as *mut TriggerClass);
                }
            }
            i.postfix_inc();
        }
    }
    if ((*TriggerPoolCount_190_get_mut()) >= (64)) {
        return std::ptr::null_mut();
    }
    let mut t: *mut TriggerClass =
        (&mut (*TriggerPool_189_get_mut())
            [(*TriggerPoolCount_190_get_mut()) as usize]
            as *mut TriggerClass);
    (*t).Id = (*TriggerPoolCount_190_get_mut());
    (*t).Class = type_;
    (*t).AttachCount = 0;
    (*t).Cell = (-1_i32 as i16);
    (*TriggerPoolCount_190_get_mut()).postfix_inc();
    return t;
}
pub unsafe fn House_Bit_192(mut house: *mut HouseClass) -> i32 {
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
struct SeenBuff_68_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuff_68_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuff_68_SyncCell<T> {}
unsafe impl<T> Send for SeenBuff_68_SyncCell<T> {}

unsafe fn __static_init_SeenBuff_68() -> SeenBuff_68_SyncCell<GraphicBufferClass> {
    SeenBuff_68_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static SeenBuff_68: std::sync::OnceLock<SeenBuff_68_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_68_get() -> &'static GraphicBufferClass {
    &SeenBuff_68.get_or_init(|| unsafe { __static_init_SeenBuff_68() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_68_get_mut() -> &'static mut GraphicBufferClass {
    let cell = SeenBuff_68.get_or_init(|| unsafe { __static_init_SeenBuff_68() });
    &mut (*(cell as *const SeenBuff_68_SyncCell<GraphicBufferClass> as *mut SeenBuff_68_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HidPage_69_SyncCell<T>(T);
impl<T> std::ops::Deref for HidPage_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HidPage_69_SyncCell<T> {}
unsafe impl<T> Send for HidPage_69_SyncCell<T> {}

unsafe fn __static_init_HidPage_69() -> HidPage_69_SyncCell<GraphicBufferClass> {
    HidPage_69_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HidPage_69: std::sync::OnceLock<HidPage_69_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HidPage_69_get() -> &'static GraphicBufferClass {
    &HidPage_69.get_or_init(|| unsafe { __static_init_HidPage_69() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HidPage_69_get_mut() -> &'static mut GraphicBufferClass {
    let cell = HidPage_69.get_or_init(|| unsafe { __static_init_HidPage_69() });
    &mut (*(cell as *const HidPage_69_SyncCell<GraphicBufferClass> as *mut HidPage_69_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenPage_70_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenPage_70_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenPage_70_SyncCell<T> {}
unsafe impl<T> Send for SeenPage_70_SyncCell<T> {}

unsafe fn __static_init_SeenPage_70() -> SeenPage_70_SyncCell<GraphicBufferClass> {
    SeenPage_70_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static SeenPage_70: std::sync::OnceLock<SeenPage_70_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenPage_70_get() -> &'static GraphicBufferClass {
    &SeenPage_70.get_or_init(|| unsafe { __static_init_SeenPage_70() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenPage_70_get_mut() -> &'static mut GraphicBufferClass {
    let cell = SeenPage_70.get_or_init(|| unsafe { __static_init_SeenPage_70() });
    &mut (*(cell as *const SeenPage_70_SyncCell<GraphicBufferClass> as *mut SeenPage_70_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPageStorage_193_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPageStorage_193_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPageStorage_193_SyncCell<T> {}
unsafe impl<T> Send for LogicPageStorage_193_SyncCell<T> {}

unsafe fn __static_init_LogicPageStorage_193() -> LogicPageStorage_193_SyncCell<GraphicBufferClass> {
    LogicPageStorage_193_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static LogicPageStorage_193: std::sync::OnceLock<LogicPageStorage_193_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPageStorage_193_get() -> &'static GraphicBufferClass {
    &LogicPageStorage_193.get_or_init(|| unsafe { __static_init_LogicPageStorage_193() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPageStorage_193_get_mut() -> &'static mut GraphicBufferClass {
    let cell = LogicPageStorage_193.get_or_init(|| unsafe { __static_init_LogicPageStorage_193() });
    &mut (*(cell as *const LogicPageStorage_193_SyncCell<GraphicBufferClass> as *mut LogicPageStorage_193_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPage_71_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPage_71_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPage_71_SyncCell<T> {}
unsafe impl<T> Send for LogicPage_71_SyncCell<T> {}

unsafe fn __static_init_LogicPage_71() -> LogicPage_71_SyncCell<*mut GraphicBufferClass> {
    LogicPage_71_SyncCell(unsafe { 
        (&raw mut (*LogicPageStorage_193_get_mut())
            as *mut GraphicBufferClass)
    
    })
}

/// The static, initialised exactly once.
pub static LogicPage_71: std::sync::OnceLock<LogicPage_71_SyncCell<*mut GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_71_get() -> &'static *mut GraphicBufferClass {
    &LogicPage_71.get_or_init(|| unsafe { __static_init_LogicPage_71() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_71_get_mut() -> &'static mut *mut GraphicBufferClass {
    let cell = LogicPage_71.get_or_init(|| unsafe { __static_init_LogicPage_71() });
    &mut (*(cell as *const LogicPage_71_SyncCell<*mut GraphicBufferClass> as *mut LogicPage_71_SyncCell<*mut GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GamePalette_72_SyncCell<T>(T);
impl<T> std::ops::Deref for GamePalette_72_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GamePalette_72_SyncCell<T> {}
unsafe impl<T> Send for GamePalette_72_SyncCell<T> {}

unsafe fn __static_init_GamePalette_72() -> GamePalette_72_SyncCell<PaletteClass> {
    GamePalette_72_SyncCell(unsafe { 
        {
            let mut __v: PaletteClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static GamePalette_72: std::sync::OnceLock<GamePalette_72_SyncCell<PaletteClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_72_get() -> &'static PaletteClass {
    &GamePalette_72.get_or_init(|| unsafe { __static_init_GamePalette_72() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_72_get_mut() -> &'static mut PaletteClass {
    let cell = GamePalette_72.get_or_init(|| unsafe { __static_init_GamePalette_72() });
    &mut (*(cell as *const GamePalette_72_SyncCell<PaletteClass> as *mut GamePalette_72_SyncCell<PaletteClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OriginalPalette_73_SyncCell<T>(T);
impl<T> std::ops::Deref for OriginalPalette_73_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OriginalPalette_73_SyncCell<T> {}
unsafe impl<T> Send for OriginalPalette_73_SyncCell<T> {}

unsafe fn __static_init_OriginalPalette_73() -> OriginalPalette_73_SyncCell<PaletteClass> {
    OriginalPalette_73_SyncCell(unsafe { 
        {
            let mut __v: PaletteClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static OriginalPalette_73: std::sync::OnceLock<OriginalPalette_73_SyncCell<PaletteClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OriginalPalette_73_get() -> &'static PaletteClass {
    &OriginalPalette_73.get_or_init(|| unsafe { __static_init_OriginalPalette_73() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OriginalPalette_73_get_mut() -> &'static mut PaletteClass {
    let cell = OriginalPalette_73.get_or_init(|| unsafe { __static_init_OriginalPalette_73() });
    &mut (*(cell as *const OriginalPalette_73_SyncCell<PaletteClass> as *mut OriginalPalette_73_SyncCell<PaletteClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ColorRemaps_74_SyncCell<T>(T);
impl<T> std::ops::Deref for ColorRemaps_74_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ColorRemaps_74_SyncCell<T> {}
unsafe impl<T> Send for ColorRemaps_74_SyncCell<T> {}

unsafe fn __static_init_ColorRemaps_74() -> ColorRemaps_74_SyncCell<[RemapControlType; 11]> {
    ColorRemaps_74_SyncCell(unsafe { 
        std::array::from_fn::<_, 11, _>(|_| {
            let mut __v: RemapControlType = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static ColorRemaps_74: std::sync::OnceLock<ColorRemaps_74_SyncCell<[RemapControlType; 11]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ColorRemaps_74_get() -> &'static [RemapControlType; 11] {
    &ColorRemaps_74.get_or_init(|| unsafe { __static_init_ColorRemaps_74() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ColorRemaps_74_get_mut() -> &'static mut [RemapControlType; 11] {
    let cell = ColorRemaps_74.get_or_init(|| unsafe { __static_init_ColorRemaps_74() });
    &mut (*(cell as *const ColorRemaps_74_SyncCell<[RemapControlType; 11]> as *mut ColorRemaps_74_SyncCell<[RemapControlType; 11]>)).0
}
pub unsafe fn Palette_Fade_194(mut value: u8, mut color: i32, mut amount: i32) -> i32 {
    let mut v: i32 = ((((value as i32) * ((255) - (amount))) + ((color) * (amount))) / (255));
    if ((v) < (0)) {
        v = 0;
    }
    if ((v) > (255)) {
        v = 255;
    }
    return v;
}
pub unsafe fn Build_Fading_Table_195(
    mut palette: *const u8,
    mut table: *mut u8,
    mut color: i32,
    mut amount: i32,
) {
    (*Stub_PaletteBuildCount_135_get_mut()).postfix_inc();
    if (!(!(palette).is_null())) || (!(!(table).is_null())) {
        return;
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (256)) {
            'for_body: {
                (*table.offset((i) as isize)) =
                    ((unsafe { Palette_Fade_194((*palette.offset((i) as isize)), color, amount) })
                        as u8);
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn Conquer_Build_Fading_Table_196(
    palette: *const PaletteClass,
    mut table: *mut u8,
    mut color: i32,
    mut amount: i32,
) {
    (unsafe { Build_Fading_Table_195((*palette).Data.as_ptr(), table, color, amount) });
}
pub unsafe fn Make_Fading_Table_197(
    palette: *const PaletteClass,
    mut table: *mut u8,
    mut color: i32,
    mut amount: i32,
) {
    (unsafe { Build_Fading_Table_195((*palette).Data.as_ptr(), table, color, amount) });
}
pub unsafe fn Build_Translucent_Impl_198(
    palette: *const PaletteClass,
    mut cols: *const TLucentType,
    mut count: i32,
    mut table: *mut u8,
) {
    (*Stub_PaletteBuildCount_135_get_mut()).postfix_inc();
    if (!(!(cols).is_null())) || (!(!(table).is_null())) {
        return;
    }
    {
        let mut e: i32 = 0;
        'loop_: while ((e) < (count)) {
            'for_body: {
                {
                    let mut i: i32 = 0;
                    'loop__16: while ((i) < (256)) {
                        'for_body_14: {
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
pub unsafe fn Build_Translucent_Table_199(
    palette: *const PaletteClass,
    mut cols: *const TLucentType,
    mut count: i32,
    mut table: *mut u8,
) {
    (unsafe { Build_Translucent_Impl_198(palette, cols, count, table) });
}
pub unsafe fn Conquer_Build_Translucent_Table_200(
    palette: *const PaletteClass,
    mut cols: *const TLucentType,
    mut count: i32,
    mut table: *mut u8,
) {
    (unsafe { Build_Translucent_Impl_198(palette, cols, count, table) });
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Theaters_75_SyncCell<T>(T);
impl<T> std::ops::Deref for Theaters_75_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Theaters_75_SyncCell<T> {}
unsafe impl<T> Send for Theaters_75_SyncCell<T> {}

unsafe fn __static_init_Theaters_75() -> Theaters_75_SyncCell<[TheaterDataType; 3]> {
    Theaters_75_SyncCell(unsafe { 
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
        ]
    
    })
}

/// The static, initialised exactly once.
pub static Theaters_75: std::sync::OnceLock<Theaters_75_SyncCell<[TheaterDataType; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Theaters_75_get() -> &'static [TheaterDataType; 3] {
    &Theaters_75.get_or_init(|| unsafe { __static_init_Theaters_75() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Theaters_75_get_mut() -> &'static mut [TheaterDataType; 3] {
    let cell = Theaters_75.get_or_init(|| unsafe { __static_init_Theaters_75() });
    &mut (*(cell as *const Theaters_75_SyncCell<[TheaterDataType; 3]> as *mut Theaters_75_SyncCell<[TheaterDataType; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TheaterBufferObj_201_SyncCell<T>(T);
impl<T> std::ops::Deref for TheaterBufferObj_201_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TheaterBufferObj_201_SyncCell<T> {}
unsafe impl<T> Send for TheaterBufferObj_201_SyncCell<T> {}

unsafe fn __static_init_TheaterBufferObj_201() -> TheaterBufferObj_201_SyncCell<Buffer> {
    TheaterBufferObj_201_SyncCell(unsafe { 
        {
            let mut __v: Buffer = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static TheaterBufferObj_201: std::sync::OnceLock<TheaterBufferObj_201_SyncCell<Buffer>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TheaterBufferObj_201_get() -> &'static Buffer {
    &TheaterBufferObj_201.get_or_init(|| unsafe { __static_init_TheaterBufferObj_201() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TheaterBufferObj_201_get_mut() -> &'static mut Buffer {
    let cell = TheaterBufferObj_201.get_or_init(|| unsafe { __static_init_TheaterBufferObj_201() });
    &mut (*(cell as *const TheaterBufferObj_201_SyncCell<Buffer> as *mut TheaterBufferObj_201_SyncCell<Buffer>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TheaterBuffer_76_SyncCell<T>(T);
impl<T> std::ops::Deref for TheaterBuffer_76_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TheaterBuffer_76_SyncCell<T> {}
unsafe impl<T> Send for TheaterBuffer_76_SyncCell<T> {}

unsafe fn __static_init_TheaterBuffer_76() -> TheaterBuffer_76_SyncCell<*mut Buffer> {
    TheaterBuffer_76_SyncCell(unsafe { 
        (&raw mut (*TheaterBufferObj_201_get_mut())
            as *mut Buffer)
    
    })
}

/// The static, initialised exactly once.
pub static TheaterBuffer_76: std::sync::OnceLock<TheaterBuffer_76_SyncCell<*mut Buffer>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TheaterBuffer_76_get() -> &'static *mut Buffer {
    &TheaterBuffer_76.get_or_init(|| unsafe { __static_init_TheaterBuffer_76() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TheaterBuffer_76_get_mut() -> &'static mut *mut Buffer {
    let cell = TheaterBuffer_76.get_or_init(|| unsafe { __static_init_TheaterBuffer_76() });
    &mut (*(cell as *const TheaterBuffer_76_SyncCell<*mut Buffer> as *mut TheaterBuffer_76_SyncCell<*mut Buffer>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FastKey_77_SyncCell<T>(T);
impl<T> std::ops::Deref for FastKey_77_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FastKey_77_SyncCell<T> {}
unsafe impl<T> Send for FastKey_77_SyncCell<T> {}

unsafe fn __static_init_FastKey_77() -> FastKey_77_SyncCell<*mut c_void> {
    FastKey_77_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static FastKey_77: std::sync::OnceLock<FastKey_77_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FastKey_77_get() -> &'static *mut c_void {
    &FastKey_77.get_or_init(|| unsafe { __static_init_FastKey_77() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FastKey_77_get_mut() -> &'static mut *mut c_void {
    let cell = FastKey_77.get_or_init(|| unsafe { __static_init_FastKey_77() });
    &mut (*(cell as *const FastKey_77_SyncCell<*mut c_void> as *mut FastKey_77_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastTheater_78_SyncCell<T>(T);
impl<T> std::ops::Deref for LastTheater_78_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastTheater_78_SyncCell<T> {}
unsafe impl<T> Send for LastTheater_78_SyncCell<T> {}

unsafe fn __static_init_LastTheater_78() -> LastTheater_78_SyncCell<TheaterType> {
    LastTheater_78_SyncCell(unsafe {  TheaterType_THEATER_NONE 
    })
}

/// The static, initialised exactly once.
pub static LastTheater_78: std::sync::OnceLock<LastTheater_78_SyncCell<TheaterType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastTheater_78_get() -> &'static TheaterType {
    &LastTheater_78.get_or_init(|| unsafe { __static_init_LastTheater_78() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastTheater_78_get_mut() -> &'static mut TheaterType {
    let cell = LastTheater_78.get_or_init(|| unsafe { __static_init_LastTheater_78() });
    &mut (*(cell as *const LastTheater_78_SyncCell<TheaterType> as *mut LastTheater_78_SyncCell<TheaterType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TheaterData_80_SyncCell<T>(T);
impl<T> std::ops::Deref for TheaterData_80_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TheaterData_80_SyncCell<T> {}
unsafe impl<T> Send for TheaterData_80_SyncCell<T> {}

unsafe fn __static_init_TheaterData_80() -> TheaterData_80_SyncCell<*mut MFCD> {
    TheaterData_80_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static TheaterData_80: std::sync::OnceLock<TheaterData_80_SyncCell<*mut MFCD>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TheaterData_80_get() -> &'static *mut MFCD {
    &TheaterData_80.get_or_init(|| unsafe { __static_init_TheaterData_80() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TheaterData_80_get_mut() -> &'static mut *mut MFCD {
    let cell = TheaterData_80.get_or_init(|| unsafe { __static_init_TheaterData_80() });
    &mut (*(cell as *const TheaterData_80_SyncCell<*mut MFCD> as *mut TheaterData_80_SyncCell<*mut MFCD>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DummyIconset_202_SyncCell<T>(T);
impl<T> std::ops::Deref for DummyIconset_202_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DummyIconset_202_SyncCell<T> {}
unsafe impl<T> Send for DummyIconset_202_SyncCell<T> {}

unsafe fn __static_init_DummyIconset_202() -> DummyIconset_202_SyncCell<[u8; 256]> {
    DummyIconset_202_SyncCell(unsafe {  [0_u8; 256] 
    })
}

/// The static, initialised exactly once.
pub static DummyIconset_202: std::sync::OnceLock<DummyIconset_202_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DummyIconset_202_get() -> &'static [u8; 256] {
    &DummyIconset_202.get_or_init(|| unsafe { __static_init_DummyIconset_202() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DummyIconset_202_get_mut() -> &'static mut [u8; 256] {
    let cell = DummyIconset_202.get_or_init(|| unsafe { __static_init_DummyIconset_202() });
    &mut (*(cell as *const DummyIconset_202_SyncCell<[u8; 256]> as *mut DummyIconset_202_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DummyIconsetInit_203_SyncCell<T>(T);
impl<T> std::ops::Deref for DummyIconsetInit_203_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DummyIconsetInit_203_SyncCell<T> {}
unsafe impl<T> Send for DummyIconsetInit_203_SyncCell<T> {}

unsafe fn __static_init_DummyIconsetInit_203() -> DummyIconsetInit_203_SyncCell<bool> {
    DummyIconsetInit_203_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static DummyIconsetInit_203: std::sync::OnceLock<DummyIconsetInit_203_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DummyIconsetInit_203_get() -> &'static bool {
    &DummyIconsetInit_203.get_or_init(|| unsafe { __static_init_DummyIconsetInit_203() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DummyIconsetInit_203_get_mut() -> &'static mut bool {
    let cell = DummyIconsetInit_203.get_or_init(|| unsafe { __static_init_DummyIconsetInit_203() });
    &mut (*(cell as *const DummyIconsetInit_203_SyncCell<bool> as *mut DummyIconsetInit_203_SyncCell<bool>)).0
}
pub unsafe fn Dummy_Iconset_Ptr_204() -> *mut u8 {
    if !(*DummyIconsetInit_203_get_mut()) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (256)) {
                'for_body: {
                    (*DummyIconset_202_get_mut())
                        [(i) as usize] = (i as u8);
                }
                i.postfix_inc();
            }
        }
        (*DummyIconsetInit_203_get_mut()) = true;
    }
    return (*DummyIconset_202_get_mut()).as_mut_ptr();
}

pub unsafe fn Load_Alloc_Data_205(file: *mut RawFileClass) -> *const c_void {
    (*Stub_LoadAllocCount_138_get_mut()).postfix_inc();
    return ((unsafe { Dummy_Iconset_Ptr_204() }) as *const c_void);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INISection_206_SyncCell<T>(T);
impl<T> std::ops::Deref for INISection_206_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for INISection_206_SyncCell<T> {}
unsafe impl<T> Send for INISection_206_SyncCell<T> {}

unsafe fn __static_init_INISection_206() -> INISection_206_SyncCell<[[c_char; 32]; 256]> {
    INISection_206_SyncCell(unsafe {  [[(0 as c_char); 32]; 256] 
    })
}

/// The static, initialised exactly once.
pub static INISection_206: std::sync::OnceLock<INISection_206_SyncCell<[[c_char; 32]; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INISection_206_get() -> &'static [[c_char; 32]; 256] {
    &INISection_206.get_or_init(|| unsafe { __static_init_INISection_206() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INISection_206_get_mut() -> &'static mut [[c_char; 32]; 256] {
    let cell = INISection_206.get_or_init(|| unsafe { __static_init_INISection_206() });
    &mut (*(cell as *const INISection_206_SyncCell<[[c_char; 32]; 256]> as *mut INISection_206_SyncCell<[[c_char; 32]; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INIEntry_207_SyncCell<T>(T);
impl<T> std::ops::Deref for INIEntry_207_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for INIEntry_207_SyncCell<T> {}
unsafe impl<T> Send for INIEntry_207_SyncCell<T> {}

unsafe fn __static_init_INIEntry_207() -> INIEntry_207_SyncCell<[[c_char; 64]; 256]> {
    INIEntry_207_SyncCell(unsafe {  [[(0 as c_char); 64]; 256] 
    })
}

/// The static, initialised exactly once.
pub static INIEntry_207: std::sync::OnceLock<INIEntry_207_SyncCell<[[c_char; 64]; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INIEntry_207_get() -> &'static [[c_char; 64]; 256] {
    &INIEntry_207.get_or_init(|| unsafe { __static_init_INIEntry_207() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INIEntry_207_get_mut() -> &'static mut [[c_char; 64]; 256] {
    let cell = INIEntry_207.get_or_init(|| unsafe { __static_init_INIEntry_207() });
    &mut (*(cell as *const INIEntry_207_SyncCell<[[c_char; 64]; 256]> as *mut INIEntry_207_SyncCell<[[c_char; 64]; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INIValue_208_SyncCell<T>(T);
impl<T> std::ops::Deref for INIValue_208_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for INIValue_208_SyncCell<T> {}
unsafe impl<T> Send for INIValue_208_SyncCell<T> {}

unsafe fn __static_init_INIValue_208() -> INIValue_208_SyncCell<[i32; 256]> {
    INIValue_208_SyncCell(unsafe {  [0_i32; 256] 
    })
}

/// The static, initialised exactly once.
pub static INIValue_208: std::sync::OnceLock<INIValue_208_SyncCell<[i32; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INIValue_208_get() -> &'static [i32; 256] {
    &INIValue_208.get_or_init(|| unsafe { __static_init_INIValue_208() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INIValue_208_get_mut() -> &'static mut [i32; 256] {
    let cell = INIValue_208.get_or_init(|| unsafe { __static_init_INIValue_208() });
    &mut (*(cell as *const INIValue_208_SyncCell<[i32; 256]> as *mut INIValue_208_SyncCell<[i32; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INITrig_209_SyncCell<T>(T);
impl<T> std::ops::Deref for INITrig_209_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for INITrig_209_SyncCell<T> {}
unsafe impl<T> Send for INITrig_209_SyncCell<T> {}

unsafe fn __static_init_INITrig_209() -> INITrig_209_SyncCell<[*mut TriggerTypeClass; 256]> {
    INITrig_209_SyncCell(unsafe {  [std::ptr::null_mut(); 256] 
    })
}

/// The static, initialised exactly once.
pub static INITrig_209: std::sync::OnceLock<INITrig_209_SyncCell<[*mut TriggerTypeClass; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INITrig_209_get() -> &'static [*mut TriggerTypeClass; 256] {
    &INITrig_209.get_or_init(|| unsafe { __static_init_INITrig_209() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INITrig_209_get_mut() -> &'static mut [*mut TriggerTypeClass; 256] {
    let cell = INITrig_209.get_or_init(|| unsafe { __static_init_INITrig_209() });
    &mut (*(cell as *const INITrig_209_SyncCell<[*mut TriggerTypeClass; 256]> as *mut INITrig_209_SyncCell<[*mut TriggerTypeClass; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INICount_210_SyncCell<T>(T);
impl<T> std::ops::Deref for INICount_210_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for INICount_210_SyncCell<T> {}
unsafe impl<T> Send for INICount_210_SyncCell<T> {}

unsafe fn __static_init_INICount_210() -> INICount_210_SyncCell<i32> {
    INICount_210_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static INICount_210: std::sync::OnceLock<INICount_210_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INICount_210_get() -> &'static i32 {
    &INICount_210.get_or_init(|| unsafe { __static_init_INICount_210() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INICount_210_get_mut() -> &'static mut i32 {
    let cell = INICount_210.get_or_init(|| unsafe { __static_init_INICount_210() });
    &mut (*(cell as *const INICount_210_SyncCell<i32> as *mut INICount_210_SyncCell<i32>)).0
}
pub unsafe fn INI_Find_211(
    mut section: *const c_char,
    mut entry: *const c_char,
) -> i32 {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*INICount_210_get_mut())) {
            'for_body: {
                if ((cnc_strcmp(
                    ((*INISection_206_get_mut())
                        [(i) as usize]
                        .as_mut_ptr())
                    .cast_const(),
                    section,
                )) == (0))
                    && ((cnc_strcmp(
                        ((*INIEntry_207_get_mut())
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
pub unsafe fn INI_Upsert_212(
    mut section: *const c_char,
    mut entry: *const c_char,
) -> i32 {
    let mut idx: i32 = (unsafe { INI_Find_211(section, entry) });
    if ((idx) >= (0)) {
        return idx;
    }
    if ((*INICount_210_get_mut()) >= (256)) {
        return -1_i32;
    }
    idx = (*INICount_210_get_mut()).postfix_inc();
    (unsafe {
        Copy_Name_79(
            (*INISection_206_get_mut())[(idx) as usize]
                .as_mut_ptr(),
            section,
            32,
        )
    });
    (unsafe {
        Copy_Name_79(
            (*INIEntry_207_get_mut())[(idx) as usize]
                .as_mut_ptr(),
            entry,
            64,
        )
    });
    (*INIValue_208_get_mut())[(idx) as usize] = 0;
    (*INITrig_209_get_mut())[(idx) as usize] =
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
        let mut idx: i32 = (unsafe { INI_Find_211(section, entry) });
        return if ((idx) >= (0)) {
            (*INIValue_208_get_mut())[(idx) as usize]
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
        let mut idx: i32 = (unsafe { INI_Upsert_212(section, entry) });
        if ((idx) >= (0)) {
            (*INIValue_208_get_mut())[(idx) as usize] = value;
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
        let mut idx: i32 = (unsafe { INI_Find_211(section, entry) });
        return if ((idx) >= (0)) {
            (*INITrig_209_get_mut())[(idx) as usize]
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
        let mut idx: i32 = (unsafe { INI_Upsert_212(section, entry) });
        if ((idx) >= (0)) {
            (*INITrig_209_get_mut())[(idx) as usize] = value;
        }
    }
pub unsafe fn Entry_Count(this: *const Self, mut section: *const c_char) -> i32 {
        let mut n: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (*INICount_210_get_mut())) {
                'for_body: {
                    if ((cnc_strcmp(
                        ((*INISection_206_get_mut())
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
            'loop_: while ((i) < (*INICount_210_get_mut())) {
                'for_body: {
                    if ((cnc_strcmp(
                        ((*INISection_206_get_mut())
                            [(i) as usize]
                            .as_mut_ptr())
                        .cast_const(),
                        section,
                    )) != (0))
                    {
                        break 'for_body;
                    }
                    if ((n) == (index)) {
                        return ((*INIEntry_207_get_mut())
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
            ((*UUSection_215_get_mut()).as_mut_ptr())
                .cast_const(),
        )) != (0))
            || (!(!(buffer).is_null()))
        {
            return 0;
        }
        let mut n: i32 = if ((*UULen_214_get_mut()) < (size)) {
            (*UULen_214_get_mut())
        } else {
            size
        };
        if ((n) > (0)) {
            {
                let mut __tmp_7 = { (n as usize) };
                if __tmp_7 != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        ((*UUData_213_get_mut()).as_mut_ptr()
                            as *const c_void),
                        buffer,
                        __tmp_7,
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
                (*UUSection_215_get_mut()).as_mut_ptr();
            let _cap: i32 = (::std::mem::size_of::<[c_char; 64]>() as i32);
            Copy_Name_79(_dst, section, _cap)
        });
        (*UULen_214_get_mut()) =
            if ((len) > (32768)) { 32768 } else { len };
        if (!(buffer).is_null())
            && ((*UULen_214_get_mut()) > (0))
        {
            {
                let mut __tmp_8 =
                    { ((*UULen_214_get_mut()) as usize) };
                if __tmp_8 != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        buffer,
                        ((*UUData_213_get_mut()).as_mut_ptr()
                            as *mut c_void),
                        __tmp_8,
                    )
                }
                ((*UUData_213_get_mut()).as_mut_ptr()
                    as *mut c_void)
            };
        }
    }
pub unsafe fn Clear(this: *mut Self, mut section: *const c_char) {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*INICount_210_get_mut())) {
            if ((cnc_strcmp(
                ((*INISection_206_get_mut())[(i) as usize]
                    .as_mut_ptr())
                .cast_const(),
                section,
            )) == (0))
            {
                {
                    let mut j: i32 = i;
                    'loop__17: while (((j) + (1))
                        < (*INICount_210_get_mut()))
                    {
                        'for_body: {
                            (unsafe {
                                let _dst: *mut c_char = (*INISection_206_get_mut())[(j) as usize]
                                    .as_mut_ptr();
                                let _src: *const c_char = ((*INISection_206_get_mut())[((j) + (1)) as usize]
                                    .as_mut_ptr())
                                .cast_const();
                                Copy_Name_79(_dst, _src, 32)
                            });
                            (unsafe {
                                let _dst: *mut c_char =
                                    (*INIEntry_207_get_mut())
                                        [(j) as usize]
                                        .as_mut_ptr();
                                let _src: *const c_char = ((*INIEntry_207_get_mut())[((j) + (1)) as usize]
                                    .as_mut_ptr())
                                .cast_const();
                                Copy_Name_79(_dst, _src, 64)
                            });
                            (*INIValue_208_get_mut())
                                [(j) as usize] =
                                (*INIValue_208_get_mut())
                                    [((j) + (1)) as usize];
                            (*INITrig_209_get_mut())
                                [(j) as usize] =
                                (*INITrig_209_get_mut())
                                    [((j) + (1)) as usize];
                        }
                        j.postfix_inc();
                    }
                }
                (*INICount_210_get_mut()).postfix_dec();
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
        let mut idx: i32 = (unsafe { INI_Upsert_212(section, entry) });
        if ((idx) >= (0)) {
            (*INITrig_209_get_mut())[(idx) as usize] = trigger;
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
        return (*INICount_210_get_mut());
    }
pub unsafe fn Stub_Int_At(this: *const Self, mut index: i32) -> i32 {
        return if (((index) >= (0))
            && ((index) < (*INICount_210_get_mut())))
        {
            (*INIValue_208_get_mut())[(index) as usize]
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
struct UUData_213_SyncCell<T>(T);
impl<T> std::ops::Deref for UUData_213_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UUData_213_SyncCell<T> {}
unsafe impl<T> Send for UUData_213_SyncCell<T> {}

unsafe fn __static_init_UUData_213() -> UUData_213_SyncCell<[u8; 32768]> {
    UUData_213_SyncCell(unsafe {  [0_u8; 32768] 
    })
}

/// The static, initialised exactly once.
pub static UUData_213: std::sync::OnceLock<UUData_213_SyncCell<[u8; 32768]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UUData_213_get() -> &'static [u8; 32768] {
    &UUData_213.get_or_init(|| unsafe { __static_init_UUData_213() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UUData_213_get_mut() -> &'static mut [u8; 32768] {
    let cell = UUData_213.get_or_init(|| unsafe { __static_init_UUData_213() });
    &mut (*(cell as *const UUData_213_SyncCell<[u8; 32768]> as *mut UUData_213_SyncCell<[u8; 32768]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UULen_214_SyncCell<T>(T);
impl<T> std::ops::Deref for UULen_214_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UULen_214_SyncCell<T> {}
unsafe impl<T> Send for UULen_214_SyncCell<T> {}

unsafe fn __static_init_UULen_214() -> UULen_214_SyncCell<i32> {
    UULen_214_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static UULen_214: std::sync::OnceLock<UULen_214_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UULen_214_get() -> &'static i32 {
    &UULen_214.get_or_init(|| unsafe { __static_init_UULen_214() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UULen_214_get_mut() -> &'static mut i32 {
    let cell = UULen_214.get_or_init(|| unsafe { __static_init_UULen_214() });
    &mut (*(cell as *const UULen_214_SyncCell<i32> as *mut UULen_214_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UUSection_215_SyncCell<T>(T);
impl<T> std::ops::Deref for UUSection_215_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UUSection_215_SyncCell<T> {}
unsafe impl<T> Send for UUSection_215_SyncCell<T> {}

unsafe fn __static_init_UUSection_215() -> UUSection_215_SyncCell<[c_char; 64]> {
    UUSection_215_SyncCell(unsafe {  [(0 as c_char); 64] 
    })
}

/// The static, initialised exactly once.
pub static UUSection_215: std::sync::OnceLock<UUSection_215_SyncCell<[c_char; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UUSection_215_get() -> &'static [c_char; 64] {
    &UUSection_215.get_or_init(|| unsafe { __static_init_UUSection_215() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UUSection_215_get_mut() -> &'static mut [c_char; 64] {
    let cell = UUSection_215.get_or_init(|| unsafe { __static_init_UUSection_215() });
    &mut (*(cell as *const UUSection_215_SyncCell<[c_char; 64]> as *mut UUSection_215_SyncCell<[c_char; 64]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _staging_buffer_81_SyncCell<T>(T);
impl<T> std::ops::Deref for _staging_buffer_81_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _staging_buffer_81_SyncCell<T> {}
unsafe impl<T> Send for _staging_buffer_81_SyncCell<T> {}

unsafe fn __static_init__staging_buffer_81() -> _staging_buffer_81_SyncCell<[c_char; 32000]> {
    _staging_buffer_81_SyncCell(unsafe {  [(0 as c_char); 32000] 
    })
}

/// The static, initialised exactly once.
pub static _staging_buffer_81: std::sync::OnceLock<_staging_buffer_81_SyncCell<[c_char; 32000]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _staging_buffer_81_get() -> &'static [c_char; 32000] {
    &_staging_buffer_81.get_or_init(|| unsafe { __static_init__staging_buffer_81() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _staging_buffer_81_get_mut() -> &'static mut [c_char; 32000] {
    let cell = _staging_buffer_81.get_or_init(|| unsafe { __static_init__staging_buffer_81() });
    &mut (*(cell as *const _staging_buffer_81_SyncCell<[c_char; 32000]> as *mut _staging_buffer_81_SyncCell<[c_char; 32000]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Scen_82_SyncCell<T>(T);
impl<T> std::ops::Deref for Scen_82_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Scen_82_SyncCell<T> {}
unsafe impl<T> Send for Scen_82_SyncCell<T> {}

unsafe fn __static_init_Scen_82() -> Scen_82_SyncCell<ScenarioClass> {
    Scen_82_SyncCell(unsafe { 
    {
        let mut __v: ScenarioClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Scen_82: std::sync::OnceLock<Scen_82_SyncCell<ScenarioClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Scen_82_get() -> &'static ScenarioClass {
    &Scen_82.get_or_init(|| unsafe { __static_init_Scen_82() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Scen_82_get_mut() -> &'static mut ScenarioClass {
    let cell = Scen_82.get_or_init(|| unsafe { __static_init_Scen_82() });
    &mut (*(cell as *const Scen_82_SyncCell<ScenarioClass> as *mut Scen_82_SyncCell<ScenarioClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Map_83_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Map_83_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Map_83_SyncCell<T> {}
unsafe impl<T> Send for Debug_Map_83_SyncCell<T> {}

unsafe fn __static_init_Debug_Map_83() -> Debug_Map_83_SyncCell<bool> {
    Debug_Map_83_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Map_83: std::sync::OnceLock<Debug_Map_83_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Map_83_get() -> &'static bool {
    &Debug_Map_83.get_or_init(|| unsafe { __static_init_Debug_Map_83() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Map_83_get_mut() -> &'static mut bool {
    let cell = Debug_Map_83.get_or_init(|| unsafe { __static_init_Debug_Map_83() });
    &mut (*(cell as *const Debug_Map_83_SyncCell<bool> as *mut Debug_Map_83_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Unshroud_84_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Unshroud_84_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Unshroud_84_SyncCell<T> {}
unsafe impl<T> Send for Debug_Unshroud_84_SyncCell<T> {}

unsafe fn __static_init_Debug_Unshroud_84() -> Debug_Unshroud_84_SyncCell<bool> {
    Debug_Unshroud_84_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Unshroud_84: std::sync::OnceLock<Debug_Unshroud_84_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Unshroud_84_get() -> &'static bool {
    &Debug_Unshroud_84.get_or_init(|| unsafe { __static_init_Debug_Unshroud_84() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Unshroud_84_get_mut() -> &'static mut bool {
    let cell = Debug_Unshroud_84.get_or_init(|| unsafe { __static_init_Debug_Unshroud_84() });
    &mut (*(cell as *const Debug_Unshroud_84_SyncCell<bool> as *mut Debug_Unshroud_84_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PassedProximity_85_SyncCell<T>(T);
impl<T> std::ops::Deref for PassedProximity_85_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PassedProximity_85_SyncCell<T> {}
unsafe impl<T> Send for PassedProximity_85_SyncCell<T> {}

unsafe fn __static_init_PassedProximity_85() -> PassedProximity_85_SyncCell<bool> {
    PassedProximity_85_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static PassedProximity_85: std::sync::OnceLock<PassedProximity_85_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PassedProximity_85_get() -> &'static bool {
    &PassedProximity_85.get_or_init(|| unsafe { __static_init_PassedProximity_85() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PassedProximity_85_get_mut() -> &'static mut bool {
    let cell = PassedProximity_85.get_or_init(|| unsafe { __static_init_PassedProximity_85() });
    &mut (*(cell as *const PassedProximity_85_SyncCell<bool> as *mut PassedProximity_85_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioInit_86_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioInit_86_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioInit_86_SyncCell<T> {}
unsafe impl<T> Send for ScenarioInit_86_SyncCell<T> {}

unsafe fn __static_init_ScenarioInit_86() -> ScenarioInit_86_SyncCell<i32> {
    ScenarioInit_86_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static ScenarioInit_86: std::sync::OnceLock<ScenarioInit_86_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_86_get() -> &'static i32 {
    &ScenarioInit_86.get_or_init(|| unsafe { __static_init_ScenarioInit_86() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_86_get_mut() -> &'static mut i32 {
    let cell = ScenarioInit_86.get_or_init(|| unsafe { __static_init_ScenarioInit_86() });
    &mut (*(cell as *const ScenarioInit_86_SyncCell<i32> as *mut ScenarioInit_86_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShareAllyVisibility_87_SyncCell<T>(T);
impl<T> std::ops::Deref for ShareAllyVisibility_87_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShareAllyVisibility_87_SyncCell<T> {}
unsafe impl<T> Send for ShareAllyVisibility_87_SyncCell<T> {}

unsafe fn __static_init_ShareAllyVisibility_87() -> ShareAllyVisibility_87_SyncCell<bool> {
    ShareAllyVisibility_87_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static ShareAllyVisibility_87: std::sync::OnceLock<ShareAllyVisibility_87_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShareAllyVisibility_87_get() -> &'static bool {
    &ShareAllyVisibility_87.get_or_init(|| unsafe { __static_init_ShareAllyVisibility_87() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShareAllyVisibility_87_get_mut() -> &'static mut bool {
    let cell = ShareAllyVisibility_87.get_or_init(|| unsafe { __static_init_ShareAllyVisibility_87() });
    &mut (*(cell as *const ShareAllyVisibility_87_SyncCell<bool> as *mut ShareAllyVisibility_87_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GlyphXClientSidebarWidthInLeptons_88_SyncCell<T>(T);
impl<T> std::ops::Deref for GlyphXClientSidebarWidthInLeptons_88_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GlyphXClientSidebarWidthInLeptons_88_SyncCell<T> {}
unsafe impl<T> Send for GlyphXClientSidebarWidthInLeptons_88_SyncCell<T> {}

unsafe fn __static_init_GlyphXClientSidebarWidthInLeptons_88() -> GlyphXClientSidebarWidthInLeptons_88_SyncCell<i32> {
    GlyphXClientSidebarWidthInLeptons_88_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static GlyphXClientSidebarWidthInLeptons_88: std::sync::OnceLock<GlyphXClientSidebarWidthInLeptons_88_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GlyphXClientSidebarWidthInLeptons_88_get() -> &'static i32 {
    &GlyphXClientSidebarWidthInLeptons_88.get_or_init(|| unsafe { __static_init_GlyphXClientSidebarWidthInLeptons_88() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GlyphXClientSidebarWidthInLeptons_88_get_mut() -> &'static mut i32 {
    let cell = GlyphXClientSidebarWidthInLeptons_88.get_or_init(|| unsafe { __static_init_GlyphXClientSidebarWidthInLeptons_88() });
    &mut (*(cell as *const GlyphXClientSidebarWidthInLeptons_88_SyncCell<i32> as *mut GlyphXClientSidebarWidthInLeptons_88_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WindowList_89_SyncCell<T>(T);
impl<T> std::ops::Deref for WindowList_89_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WindowList_89_SyncCell<T> {}
unsafe impl<T> Send for WindowList_89_SyncCell<T> {}

unsafe fn __static_init_WindowList_89() -> WindowList_89_SyncCell<[[i32; 9]; 9]> {
    WindowList_89_SyncCell(unsafe {  [[0_i32; 9]; 9] 
    })
}

/// The static, initialised exactly once.
pub static WindowList_89: std::sync::OnceLock<WindowList_89_SyncCell<[[i32; 9]; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WindowList_89_get() -> &'static [[i32; 9]; 9] {
    &WindowList_89.get_or_init(|| unsafe { __static_init_WindowList_89() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WindowList_89_get_mut() -> &'static mut [[i32; 9]; 9] {
    let cell = WindowList_89.get_or_init(|| unsafe { __static_init_WindowList_89() });
    &mut (*(cell as *const WindowList_89_SyncCell<[[i32; 9]; 9]> as *mut WindowList_89_SyncCell<[[i32; 9]; 9]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Window_90_SyncCell<T>(T);
impl<T> std::ops::Deref for Window_90_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Window_90_SyncCell<T> {}
unsafe impl<T> Send for Window_90_SyncCell<T> {}

unsafe fn __static_init_Window_90() -> Window_90_SyncCell<WindowNumberType> {
    Window_90_SyncCell(unsafe {  WindowNumberType_WINDOW_MAIN 
    })
}

/// The static, initialised exactly once.
pub static Window_90: std::sync::OnceLock<Window_90_SyncCell<WindowNumberType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Window_90_get() -> &'static WindowNumberType {
    &Window_90.get_or_init(|| unsafe { __static_init_Window_90() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Window_90_get_mut() -> &'static mut WindowNumberType {
    let cell = Window_90.get_or_init(|| unsafe { __static_init_Window_90() });
    &mut (*(cell as *const Window_90_SyncCell<WindowNumberType> as *mut Window_90_SyncCell<WindowNumberType>)).0
}
pub unsafe fn Change_Window_216(mut window: i32) {
    (*Stub_ChangeWindowCount_132_get_mut()).postfix_inc();
    (*Stub_ChangeWindowLast_133_get_mut()) = window;
}
pub unsafe fn Reset_Theater_Shapes_217() {
    (*Stub_ResetTheaterCount_134_get_mut()).postfix_inc();
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Session_91_SyncCell<T>(T);
impl<T> std::ops::Deref for Session_91_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Session_91_SyncCell<T> {}
unsafe impl<T> Send for Session_91_SyncCell<T> {}

unsafe fn __static_init_Session_91() -> Session_91_SyncCell<SessionClass> {
    Session_91_SyncCell(unsafe { 
        {
            let mut __v: SessionClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Session_91: std::sync::OnceLock<Session_91_SyncCell<SessionClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Session_91_get() -> &'static SessionClass {
    &Session_91.get_or_init(|| unsafe { __static_init_Session_91() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Session_91_get_mut() -> &'static mut SessionClass {
    let cell = Session_91.get_or_init(|| unsafe { __static_init_Session_91() });
    &mut (*(cell as *const Session_91_SyncCell<SessionClass> as *mut Session_91_SyncCell<SessionClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Rule_92_SyncCell<T>(T);
impl<T> std::ops::Deref for Rule_92_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Rule_92_SyncCell<T> {}
unsafe impl<T> Send for Rule_92_SyncCell<T> {}

unsafe fn __static_init_Rule_92() -> Rule_92_SyncCell<RulesClass> {
    Rule_92_SyncCell(unsafe { 
    {
        let mut __v: RulesClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Rule_92: std::sync::OnceLock<Rule_92_SyncCell<RulesClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Rule_92_get() -> &'static RulesClass {
    &Rule_92.get_or_init(|| unsafe { __static_init_Rule_92() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Rule_92_get_mut() -> &'static mut RulesClass {
    let cell = Rule_92.get_or_init(|| unsafe { __static_init_Rule_92() });
    &mut (*(cell as *const Rule_92_SyncCell<RulesClass> as *mut Rule_92_SyncCell<RulesClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Options_93_SyncCell<T>(T);
impl<T> std::ops::Deref for Options_93_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Options_93_SyncCell<T> {}
unsafe impl<T> Send for Options_93_SyncCell<T> {}

unsafe fn __static_init_Options_93() -> Options_93_SyncCell<OptionsClass> {
    Options_93_SyncCell(unsafe { 
        {
            let mut __v: OptionsClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Options_93: std::sync::OnceLock<Options_93_SyncCell<OptionsClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Options_93_get() -> &'static OptionsClass {
    &Options_93.get_or_init(|| unsafe { __static_init_Options_93() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Options_93_get_mut() -> &'static mut OptionsClass {
    let cell = Options_93.get_or_init(|| unsafe { __static_init_Options_93() });
    &mut (*(cell as *const Options_93_SyncCell<OptionsClass> as *mut Options_93_SyncCell<OptionsClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OutList_94_SyncCell<T>(T);
impl<T> std::ops::Deref for OutList_94_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OutList_94_SyncCell<T> {}
unsafe impl<T> Send for OutList_94_SyncCell<T> {}

unsafe fn __static_init_OutList_94() -> OutList_94_SyncCell<EventListClass> {
    OutList_94_SyncCell(unsafe { 
        {
            let mut __v: EventListClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static OutList_94: std::sync::OnceLock<OutList_94_SyncCell<EventListClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OutList_94_get() -> &'static EventListClass {
    &OutList_94.get_or_init(|| unsafe { __static_init_OutList_94() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OutList_94_get_mut() -> &'static mut EventListClass {
    let cell = OutList_94.get_or_init(|| unsafe { __static_init_OutList_94() });
    &mut (*(cell as *const OutList_94_SyncCell<EventListClass> as *mut OutList_94_SyncCell<EventListClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ChronalVortex_95_SyncCell<T>(T);
impl<T> std::ops::Deref for ChronalVortex_95_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ChronalVortex_95_SyncCell<T> {}
unsafe impl<T> Send for ChronalVortex_95_SyncCell<T> {}

unsafe fn __static_init_ChronalVortex_95() -> ChronalVortex_95_SyncCell<ChronalVortexClass> {
    ChronalVortex_95_SyncCell(unsafe { 
        {
            let mut __v: ChronalVortexClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ChronalVortex_95: std::sync::OnceLock<ChronalVortex_95_SyncCell<ChronalVortexClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ChronalVortex_95_get() -> &'static ChronalVortexClass {
    &ChronalVortex_95.get_or_init(|| unsafe { __static_init_ChronalVortex_95() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ChronalVortex_95_get_mut() -> &'static mut ChronalVortexClass {
    let cell = ChronalVortex_95.get_or_init(|| unsafe { __static_init_ChronalVortex_95() });
    &mut (*(cell as *const ChronalVortex_95_SyncCell<ChronalVortexClass> as *mut ChronalVortex_95_SyncCell<ChronalVortexClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KeyboardObj_218_SyncCell<T>(T);
impl<T> std::ops::Deref for KeyboardObj_218_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KeyboardObj_218_SyncCell<T> {}
unsafe impl<T> Send for KeyboardObj_218_SyncCell<T> {}

unsafe fn __static_init_KeyboardObj_218() -> KeyboardObj_218_SyncCell<KeyboardClass> {
    KeyboardObj_218_SyncCell(unsafe { 
        {
            let mut __v: KeyboardClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static KeyboardObj_218: std::sync::OnceLock<KeyboardObj_218_SyncCell<KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KeyboardObj_218_get() -> &'static KeyboardClass {
    &KeyboardObj_218.get_or_init(|| unsafe { __static_init_KeyboardObj_218() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KeyboardObj_218_get_mut() -> &'static mut KeyboardClass {
    let cell = KeyboardObj_218.get_or_init(|| unsafe { __static_init_KeyboardObj_218() });
    &mut (*(cell as *const KeyboardObj_218_SyncCell<KeyboardClass> as *mut KeyboardObj_218_SyncCell<KeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Keyboard_96_SyncCell<T>(T);
impl<T> std::ops::Deref for Keyboard_96_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Keyboard_96_SyncCell<T> {}
unsafe impl<T> Send for Keyboard_96_SyncCell<T> {}

unsafe fn __static_init_Keyboard_96() -> Keyboard_96_SyncCell<*mut KeyboardClass> {
    Keyboard_96_SyncCell(unsafe { 
        (&raw mut (*KeyboardObj_218_get_mut())
            as *mut KeyboardClass)
    
    })
}

/// The static, initialised exactly once.
pub static Keyboard_96: std::sync::OnceLock<Keyboard_96_SyncCell<*mut KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_96_get() -> &'static *mut KeyboardClass {
    &Keyboard_96.get_or_init(|| unsafe { __static_init_Keyboard_96() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_96_get_mut() -> &'static mut *mut KeyboardClass {
    let cell = Keyboard_96.get_or_init(|| unsafe { __static_init_Keyboard_96() });
    &mut (*(cell as *const Keyboard_96_SyncCell<*mut KeyboardClass> as *mut Keyboard_96_SyncCell<*mut KeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Buttons_97_SyncCell<T>(T);
impl<T> std::ops::Deref for Buttons_97_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Buttons_97_SyncCell<T> {}
unsafe impl<T> Send for Buttons_97_SyncCell<T> {}

unsafe fn __static_init_Buttons_97() -> Buttons_97_SyncCell<*mut GadgetClass> {
    Buttons_97_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static Buttons_97: std::sync::OnceLock<Buttons_97_SyncCell<*mut GadgetClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Buttons_97_get() -> &'static *mut GadgetClass {
    &Buttons_97.get_or_init(|| unsafe { __static_init_Buttons_97() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Buttons_97_get_mut() -> &'static mut *mut GadgetClass {
    let cell = Buttons_97.get_or_init(|| unsafe { __static_init_Buttons_97() });
    &mut (*(cell as *const Buttons_97_SyncCell<*mut GadgetClass> as *mut Buttons_97_SyncCell<*mut GadgetClass>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Map_124_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_124_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_124_SyncCell<T> {}
unsafe impl<T> Send for Map_124_SyncCell<T> {}

unsafe fn __static_init_Map_124() -> Map_124_SyncCell<DisplayClass> {
    Map_124_SyncCell(unsafe { 
    {
        let mut __v: DisplayClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Map_124: std::sync::OnceLock<Map_124_SyncCell<DisplayClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_124_get() -> &'static DisplayClass {
    &Map_124.get_or_init(|| unsafe { __static_init_Map_124() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_124_get_mut() -> &'static mut DisplayClass {
    let cell = Map_124.get_or_init(|| unsafe { __static_init_Map_124() });
    &mut (*(cell as *const Map_124_SyncCell<DisplayClass> as *mut Map_124_SyncCell<DisplayClass>)).0
}

pub unsafe fn Stub_Reset_Recorders_219() {
    (*Stub_MouseX_98_get_mut()) = 0;
    (*Stub_MouseY_99_get_mut()) = 0;
    (*Stub_ShiftDown_100_get_mut()) = 0;
    (*Stub_TargetLegalFlag_101_get_mut()) = 0;
    (*Stub_AsObjectPtr_102_get_mut()) = std::ptr::null_mut();
    (*Stub_TypeInitCount_103_get_mut()) = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*Stub_TypeInitLast_125_get_mut())
                    [(i) as usize] = 0;
            }
            i.postfix_inc();
        }
    }
    (*Stub_HideMouseCount_126_get_mut()) = 0;
    (*Stub_ShowMouseCount_127_get_mut()) = 0;
    (*Stub_SpeakCount_128_get_mut()) = 0;
    (*Stub_SpeakLast_129_get_mut()) = 0;
    (*Stub_GlyphXCount_130_get_mut()) = 0;
    (*Stub_GlyphXChecksum_131_get_mut()) = 0;
    (*Stub_ChangeWindowCount_132_get_mut()) = 0;
    (*Stub_ChangeWindowLast_133_get_mut()) = 0;
    (*Stub_ResetTheaterCount_134_get_mut()) = 0;
    (*Stub_PaletteBuildCount_135_get_mut()) = 0;
    (*Stub_RetrieveCount_136_get_mut()) = 0;
    (*Stub_LastRetrieveName_137_get_mut())[(0) as usize] =
        (0 as c_char);
    (*Stub_LoadAllocCount_138_get_mut()) = 0;
    (*Stub_FindOrMakeCount_139_get_mut()) = 0;
    (*Stub_UnselectAllCount_140_get_mut()) = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (32)) {
            'for_body: {
                (*Stub_BenchCounts_141_get_mut())
                    [(i) as usize] = 0;
            }
            i.postfix_inc();
        }
    }
    (*Stub_RandomIndex_142_get_mut()) = 0;
    (*Stub_RandomValueCount_144_get_mut()) = 0;
    (*Stub_StringWidthPerChar_145_get_mut()) = 8;
    (*Stub_StringWidthOverride_146_get_mut()) = -1_i32;
    (*Stub_DrawShapeCount_147_get_mut()) = 0;
    (*Stub_DrawShapeLastNum_148_get_mut()) = 0;
    (*Stub_DrawShapeLastX_149_get_mut()) = 0;
    (*Stub_DrawShapeLastY_150_get_mut()) = 0;
    (*Stub_DrawShapeLastWindow_151_get_mut()) = 0;
    (*Stub_DrawShapeLastFlags_152_get_mut()) = 0;
    (*INICount_210_get_mut()) = 0;
    (*UULen_214_get_mut()) = 0;
    (*UUSection_215_get_mut())[(0) as usize] =
        (0 as c_char);
    (*TriggerPoolCount_190_get_mut()) = 0;
    (unsafe {
        EventListClass::Stub_Reset(
            &raw mut (*OutList_94_get_mut()),
        )
    });
    (*ChronalVortex_95_get_mut()).SetRedrawCount = 0;
    (*ChronalVortex_95_get_mut()).RenderCount = 0;
    (*Options_93_get_mut()).FixupCount = 0;
    (*KeyboardObj_218_get_mut()).MouseQX = 0;
    (*KeyboardObj_218_get_mut()).MouseQY = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (64)) {
            'for_body: {
                (*SmudgeStubTable_181_get_mut())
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
                (*OverlayStubTable_180_get_mut())
                    [(i) as usize]
                    .IsWall = false;
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn Stub_Recorder_Snapshot_220(mut out: *mut i64, mut len: i32) -> i32 {
    let mut vals: [i64; 64] = [0_i64; 64];
    let mut n: i32 = 0;
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_MouseX_98_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_MouseY_99_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_ShiftDown_100_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_TargetLegalFlag_101_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_TypeInitCount_103_get_mut()) as i64);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                vals[(n.postfix_inc()) as usize] =
                    ((*Stub_TypeInitLast_125_get_mut())
                        [(i) as usize] as i64);
            }
            i.postfix_inc();
        }
    }
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_HideMouseCount_126_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_ShowMouseCount_127_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_SpeakCount_128_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_SpeakLast_129_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_GlyphXCount_130_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_GlyphXChecksum_131_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_ChangeWindowCount_132_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_ChangeWindowLast_133_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_ResetTheaterCount_134_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_PaletteBuildCount_135_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_RetrieveCount_136_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_LoadAllocCount_138_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_FindOrMakeCount_139_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_UnselectAllCount_140_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_BenchCounts_141_get_mut())
            [(BenchType_BENCH_TACTICAL) as usize] as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_BenchCounts_141_get_mut())
            [(BenchType_BENCH_OBJECTS) as usize] as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_BenchCounts_141_get_mut())
            [(BenchType_BENCH_SHROUD) as usize] as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*ChronalVortex_95_get_mut()).SetRedrawCount as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*ChronalVortex_95_get_mut()).RenderCount as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Options_93_get_mut()).FixupCount as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*OutList_94_get_mut()).AddCount as i64);
    vals[(n.postfix_inc()) as usize] = ((*OutList_94_get_mut())
        .Last
        .Type as i64);
    vals[(n.postfix_inc()) as usize] = ((*OutList_94_get_mut())
        .Last
        .Param1 as i64);
    vals[(n.postfix_inc()) as usize] = ((*OutList_94_get_mut())
        .Last
        .Param2 as i64);
    vals[(n.postfix_inc()) as usize] =
        ((!((*Stub_AsObjectPtr_102_get_mut()).is_null()))
            as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_RandomIndex_142_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_DrawShapeCount_147_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_DrawShapeLastNum_148_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_DrawShapeLastX_149_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_DrawShapeLastY_150_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_DrawShapeLastWindow_151_get_mut()) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*Stub_DrawShapeLastFlags_152_get_mut()) as i64);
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
pub unsafe fn Stub_INI_Snapshot_221(mut out: *mut i64, mut len: i32) -> i32 {
    let mut n: i32 = 0;
    if ((len) < (1)) {
        return ((1) + ((*INICount_210_get_mut()) * (4)));
    }
    (*out.offset((n.postfix_inc()) as isize)) =
        ((*INICount_210_get_mut()) as i64);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*INICount_210_get_mut()))
            && (((n) + (3)) < (len))
        {
            'for_body: {
                let mut h1: i64 = 0_i64;
                let mut h2: i64 = 0_i64;
                {
                    let mut p: *const c_char =
                        ((*INISection_206_get_mut())
                            [(i) as usize]
                            .as_mut_ptr())
                        .cast_const();
                    'loop__18: while ((*p) != 0) {
                        'for_body_15: {
                            h1 = (((h1) * (31_i64)) + (((*p) as u8) as i64));
                        }
                        p.postfix_inc();
                    }
                }
                {
                    let mut p: *const c_char =
                        ((*INIEntry_207_get_mut())
                            [(i) as usize]
                            .as_mut_ptr())
                        .cast_const();
                    'loop__19: while ((*p) != 0) {
                        'for_body_16: {
                            h2 = (((h2) * (31_i64)) + (((*p) as u8) as i64));
                        }
                        p.postfix_inc();
                    }
                }
                (*out.offset((n.postfix_inc()) as isize)) = h1;
                (*out.offset((n.postfix_inc()) as isize)) = h2;
                (*out.offset((n.postfix_inc()) as isize)) =
                    ((*INIValue_208_get_mut())[(i) as usize]
                        as i64);
                (*out.offset((n.postfix_inc()) as isize)) =
                    (if !((*INITrig_209_get_mut())
                        [(i) as usize])
                        .is_null()
                    {
                        (*(*INITrig_209_get_mut())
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
        ((*UULen_214_get_mut()) as i64);
    let mut hu: i64 = 0_i64;
    {
        let mut p: *const c_char =
            ((*UUSection_215_get_mut()).as_mut_ptr())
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
        'loop_: while (((i) < (*UULen_214_get_mut()))
            && ((i) < (64)))
            && ((n) < (len))
        {
            'for_body: {
                (*out.offset((n.postfix_inc()) as isize)) =
                    ((*UUData_213_get_mut())[(i) as usize]
                        as i64);
            }
            i.postfix_inc();
        }
    }
    return n;
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub unsafe fn Bound_222(mut value: i32, mut low: i32, mut high: i32) -> i32 {
    if ((value) < (low)) {
        return low;
    }
    if ((value) > (high)) {
        return high;
    }
    return value;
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
impl TypedPtrList_VesselClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut VesselClass {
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
struct Layer_104_SyncCell<T>(T);
impl<T> std::ops::Deref for Layer_104_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Layer_104_SyncCell<T> {}
unsafe impl<T> Send for Layer_104_SyncCell<T> {}

unsafe fn __static_init_Layer_104() -> Layer_104_SyncCell<[LayerClass; 4]> {
    Layer_104_SyncCell(unsafe { 
        std::array::from_fn::<_, 4, _>(|_| {
            let mut __v: LayerClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static Layer_104: std::sync::OnceLock<Layer_104_SyncCell<[LayerClass; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Layer_104_get() -> &'static [LayerClass; 4] {
    &Layer_104.get_or_init(|| unsafe { __static_init_Layer_104() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Layer_104_get_mut() -> &'static mut [LayerClass; 4] {
    let cell = Layer_104.get_or_init(|| unsafe { __static_init_Layer_104() });
    &mut (*(cell as *const Layer_104_SyncCell<[LayerClass; 4]> as *mut Layer_104_SyncCell<[LayerClass; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FadingBrighten_105_SyncCell<T>(T);
impl<T> std::ops::Deref for FadingBrighten_105_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FadingBrighten_105_SyncCell<T> {}
unsafe impl<T> Send for FadingBrighten_105_SyncCell<T> {}

unsafe fn __static_init_FadingBrighten_105() -> FadingBrighten_105_SyncCell<[u8; 256]> {
    FadingBrighten_105_SyncCell(unsafe {  [0_u8; 256] 
    })
}

/// The static, initialised exactly once.
pub static FadingBrighten_105: std::sync::OnceLock<FadingBrighten_105_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FadingBrighten_105_get() -> &'static [u8; 256] {
    &FadingBrighten_105.get_or_init(|| unsafe { __static_init_FadingBrighten_105() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FadingBrighten_105_get_mut() -> &'static mut [u8; 256] {
    let cell = FadingBrighten_105.get_or_init(|| unsafe { __static_init_FadingBrighten_105() });
    &mut (*(cell as *const FadingBrighten_105_SyncCell<[u8; 256]> as *mut FadingBrighten_105_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FadingShade_106_SyncCell<T>(T);
impl<T> std::ops::Deref for FadingShade_106_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FadingShade_106_SyncCell<T> {}
unsafe impl<T> Send for FadingShade_106_SyncCell<T> {}

unsafe fn __static_init_FadingShade_106() -> FadingShade_106_SyncCell<[u8; 256]> {
    FadingShade_106_SyncCell(unsafe {  [0_u8; 256] 
    })
}

/// The static, initialised exactly once.
pub static FadingShade_106: std::sync::OnceLock<FadingShade_106_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FadingShade_106_get() -> &'static [u8; 256] {
    &FadingShade_106.get_or_init(|| unsafe { __static_init_FadingShade_106() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FadingShade_106_get_mut() -> &'static mut [u8; 256] {
    let cell = FadingShade_106.get_or_init(|| unsafe { __static_init_FadingShade_106() });
    &mut (*(cell as *const FadingShade_106_SyncCell<[u8; 256]> as *mut FadingShade_106_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FadingWayDark_107_SyncCell<T>(T);
impl<T> std::ops::Deref for FadingWayDark_107_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FadingWayDark_107_SyncCell<T> {}
unsafe impl<T> Send for FadingWayDark_107_SyncCell<T> {}

unsafe fn __static_init_FadingWayDark_107() -> FadingWayDark_107_SyncCell<[u8; 256]> {
    FadingWayDark_107_SyncCell(unsafe {  [0_u8; 256] 
    })
}

/// The static, initialised exactly once.
pub static FadingWayDark_107: std::sync::OnceLock<FadingWayDark_107_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FadingWayDark_107_get() -> &'static [u8; 256] {
    &FadingWayDark_107.get_or_init(|| unsafe { __static_init_FadingWayDark_107() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FadingWayDark_107_get_mut() -> &'static mut [u8; 256] {
    let cell = FadingWayDark_107.get_or_init(|| unsafe { __static_init_FadingWayDark_107() });
    &mut (*(cell as *const FadingWayDark_107_SyncCell<[u8; 256]> as *mut FadingWayDark_107_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FadingLight_108_SyncCell<T>(T);
impl<T> std::ops::Deref for FadingLight_108_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FadingLight_108_SyncCell<T> {}
unsafe impl<T> Send for FadingLight_108_SyncCell<T> {}

unsafe fn __static_init_FadingLight_108() -> FadingLight_108_SyncCell<[u8; 256]> {
    FadingLight_108_SyncCell(unsafe {  [0_u8; 256] 
    })
}

/// The static, initialised exactly once.
pub static FadingLight_108: std::sync::OnceLock<FadingLight_108_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FadingLight_108_get() -> &'static [u8; 256] {
    &FadingLight_108.get_or_init(|| unsafe { __static_init_FadingLight_108() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FadingLight_108_get_mut() -> &'static mut [u8; 256] {
    let cell = FadingLight_108.get_or_init(|| unsafe { __static_init_FadingLight_108() });
    &mut (*(cell as *const FadingLight_108_SyncCell<[u8; 256]> as *mut FadingLight_108_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FadingGreen_109_SyncCell<T>(T);
impl<T> std::ops::Deref for FadingGreen_109_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FadingGreen_109_SyncCell<T> {}
unsafe impl<T> Send for FadingGreen_109_SyncCell<T> {}

unsafe fn __static_init_FadingGreen_109() -> FadingGreen_109_SyncCell<[u8; 256]> {
    FadingGreen_109_SyncCell(unsafe {  [0_u8; 256] 
    })
}

/// The static, initialised exactly once.
pub static FadingGreen_109: std::sync::OnceLock<FadingGreen_109_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FadingGreen_109_get() -> &'static [u8; 256] {
    &FadingGreen_109.get_or_init(|| unsafe { __static_init_FadingGreen_109() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FadingGreen_109_get_mut() -> &'static mut [u8; 256] {
    let cell = FadingGreen_109.get_or_init(|| unsafe { __static_init_FadingGreen_109() });
    &mut (*(cell as *const FadingGreen_109_SyncCell<[u8; 256]> as *mut FadingGreen_109_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FadingYellow_110_SyncCell<T>(T);
impl<T> std::ops::Deref for FadingYellow_110_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FadingYellow_110_SyncCell<T> {}
unsafe impl<T> Send for FadingYellow_110_SyncCell<T> {}

unsafe fn __static_init_FadingYellow_110() -> FadingYellow_110_SyncCell<[u8; 256]> {
    FadingYellow_110_SyncCell(unsafe {  [0_u8; 256] 
    })
}

/// The static, initialised exactly once.
pub static FadingYellow_110: std::sync::OnceLock<FadingYellow_110_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FadingYellow_110_get() -> &'static [u8; 256] {
    &FadingYellow_110.get_or_init(|| unsafe { __static_init_FadingYellow_110() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FadingYellow_110_get_mut() -> &'static mut [u8; 256] {
    let cell = FadingYellow_110.get_or_init(|| unsafe { __static_init_FadingYellow_110() });
    &mut (*(cell as *const FadingYellow_110_SyncCell<[u8; 256]> as *mut FadingYellow_110_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FadingRed_111_SyncCell<T>(T);
impl<T> std::ops::Deref for FadingRed_111_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FadingRed_111_SyncCell<T> {}
unsafe impl<T> Send for FadingRed_111_SyncCell<T> {}

unsafe fn __static_init_FadingRed_111() -> FadingRed_111_SyncCell<[u8; 256]> {
    FadingRed_111_SyncCell(unsafe {  [0_u8; 256] 
    })
}

/// The static, initialised exactly once.
pub static FadingRed_111: std::sync::OnceLock<FadingRed_111_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FadingRed_111_get() -> &'static [u8; 256] {
    &FadingRed_111.get_or_init(|| unsafe { __static_init_FadingRed_111() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FadingRed_111_get_mut() -> &'static mut [u8; 256] {
    let cell = FadingRed_111.get_or_init(|| unsafe { __static_init_FadingRed_111() });
    &mut (*(cell as *const FadingRed_111_SyncCell<[u8; 256]> as *mut FadingRed_111_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TranslucentTable_112_SyncCell<T>(T);
impl<T> std::ops::Deref for TranslucentTable_112_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TranslucentTable_112_SyncCell<T> {}
unsafe impl<T> Send for TranslucentTable_112_SyncCell<T> {}

unsafe fn __static_init_TranslucentTable_112() -> TranslucentTable_112_SyncCell<[u8; 3584]> {
    TranslucentTable_112_SyncCell(unsafe {  [0_u8; 3584] 
    })
}

/// The static, initialised exactly once.
pub static TranslucentTable_112: std::sync::OnceLock<TranslucentTable_112_SyncCell<[u8; 3584]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TranslucentTable_112_get() -> &'static [u8; 3584] {
    &TranslucentTable_112.get_or_init(|| unsafe { __static_init_TranslucentTable_112() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TranslucentTable_112_get_mut() -> &'static mut [u8; 3584] {
    let cell = TranslucentTable_112.get_or_init(|| unsafe { __static_init_TranslucentTable_112() });
    &mut (*(cell as *const TranslucentTable_112_SyncCell<[u8; 3584]> as *mut TranslucentTable_112_SyncCell<[u8; 3584]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WhiteTranslucentTable_113_SyncCell<T>(T);
impl<T> std::ops::Deref for WhiteTranslucentTable_113_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WhiteTranslucentTable_113_SyncCell<T> {}
unsafe impl<T> Send for WhiteTranslucentTable_113_SyncCell<T> {}

unsafe fn __static_init_WhiteTranslucentTable_113() -> WhiteTranslucentTable_113_SyncCell<[u8; 512]> {
    WhiteTranslucentTable_113_SyncCell(unsafe {  [0_u8; 512] 
    })
}

/// The static, initialised exactly once.
pub static WhiteTranslucentTable_113: std::sync::OnceLock<WhiteTranslucentTable_113_SyncCell<[u8; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WhiteTranslucentTable_113_get() -> &'static [u8; 512] {
    &WhiteTranslucentTable_113.get_or_init(|| unsafe { __static_init_WhiteTranslucentTable_113() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WhiteTranslucentTable_113_get_mut() -> &'static mut [u8; 512] {
    let cell = WhiteTranslucentTable_113.get_or_init(|| unsafe { __static_init_WhiteTranslucentTable_113() });
    &mut (*(cell as *const WhiteTranslucentTable_113_SyncCell<[u8; 512]> as *mut WhiteTranslucentTable_113_SyncCell<[u8; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MouseTranslucentTable_114_SyncCell<T>(T);
impl<T> std::ops::Deref for MouseTranslucentTable_114_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MouseTranslucentTable_114_SyncCell<T> {}
unsafe impl<T> Send for MouseTranslucentTable_114_SyncCell<T> {}

unsafe fn __static_init_MouseTranslucentTable_114() -> MouseTranslucentTable_114_SyncCell<[u8; 1280]> {
    MouseTranslucentTable_114_SyncCell(unsafe {  [0_u8; 1280] 
    })
}

/// The static, initialised exactly once.
pub static MouseTranslucentTable_114: std::sync::OnceLock<MouseTranslucentTable_114_SyncCell<[u8; 1280]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MouseTranslucentTable_114_get() -> &'static [u8; 1280] {
    &MouseTranslucentTable_114.get_or_init(|| unsafe { __static_init_MouseTranslucentTable_114() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MouseTranslucentTable_114_get_mut() -> &'static mut [u8; 1280] {
    let cell = MouseTranslucentTable_114.get_or_init(|| unsafe { __static_init_MouseTranslucentTable_114() });
    &mut (*(cell as *const MouseTranslucentTable_114_SyncCell<[u8; 1280]> as *mut MouseTranslucentTable_114_SyncCell<[u8; 1280]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TransIconset_115_SyncCell<T>(T);
impl<T> std::ops::Deref for TransIconset_115_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TransIconset_115_SyncCell<T> {}
unsafe impl<T> Send for TransIconset_115_SyncCell<T> {}

unsafe fn __static_init_TransIconset_115() -> TransIconset_115_SyncCell<*const c_void> {
    TransIconset_115_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static TransIconset_115: std::sync::OnceLock<TransIconset_115_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TransIconset_115_get() -> &'static *const c_void {
    &TransIconset_115.get_or_init(|| unsafe { __static_init_TransIconset_115() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TransIconset_115_get_mut() -> &'static mut *const c_void {
    let cell = TransIconset_115.get_or_init(|| unsafe { __static_init_TransIconset_115() });
    &mut (*(cell as *const TransIconset_115_SyncCell<*const c_void> as *mut TransIconset_115_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitShadow_116_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitShadow_116_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitShadow_116_SyncCell<T> {}
unsafe impl<T> Send for UnitShadow_116_SyncCell<T> {}

unsafe fn __static_init_UnitShadow_116() -> UnitShadow_116_SyncCell<[u8; 512]> {
    UnitShadow_116_SyncCell(unsafe {  [0_u8; 512] 
    })
}

/// The static, initialised exactly once.
pub static UnitShadow_116: std::sync::OnceLock<UnitShadow_116_SyncCell<[u8; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitShadow_116_get() -> &'static [u8; 512] {
    &UnitShadow_116.get_or_init(|| unsafe { __static_init_UnitShadow_116() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitShadow_116_get_mut() -> &'static mut [u8; 512] {
    let cell = UnitShadow_116.get_or_init(|| unsafe { __static_init_UnitShadow_116() });
    &mut (*(cell as *const UnitShadow_116_SyncCell<[u8; 512]> as *mut UnitShadow_116_SyncCell<[u8; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitShadowAir_117_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitShadowAir_117_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitShadowAir_117_SyncCell<T> {}
unsafe impl<T> Send for UnitShadowAir_117_SyncCell<T> {}

unsafe fn __static_init_UnitShadowAir_117() -> UnitShadowAir_117_SyncCell<[u8; 512]> {
    UnitShadowAir_117_SyncCell(unsafe {  [0_u8; 512] 
    })
}

/// The static, initialised exactly once.
pub static UnitShadowAir_117: std::sync::OnceLock<UnitShadowAir_117_SyncCell<[u8; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitShadowAir_117_get() -> &'static [u8; 512] {
    &UnitShadowAir_117.get_or_init(|| unsafe { __static_init_UnitShadowAir_117() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitShadowAir_117_get_mut() -> &'static mut [u8; 512] {
    let cell = UnitShadowAir_117.get_or_init(|| unsafe { __static_init_UnitShadowAir_117() });
    &mut (*(cell as *const UnitShadowAir_117_SyncCell<[u8; 512]> as *mut UnitShadowAir_117_SyncCell<[u8; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpecialGhost_118_SyncCell<T>(T);
impl<T> std::ops::Deref for SpecialGhost_118_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpecialGhost_118_SyncCell<T> {}
unsafe impl<T> Send for SpecialGhost_118_SyncCell<T> {}

unsafe fn __static_init_SpecialGhost_118() -> SpecialGhost_118_SyncCell<[u8; 512]> {
    SpecialGhost_118_SyncCell(unsafe {  [0_u8; 512] 
    })
}

/// The static, initialised exactly once.
pub static SpecialGhost_118: std::sync::OnceLock<SpecialGhost_118_SyncCell<[u8; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpecialGhost_118_get() -> &'static [u8; 512] {
    &SpecialGhost_118.get_or_init(|| unsafe { __static_init_SpecialGhost_118() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpecialGhost_118_get_mut() -> &'static mut [u8; 512] {
    let cell = SpecialGhost_118.get_or_init(|| unsafe { __static_init_SpecialGhost_118() });
    &mut (*(cell as *const SpecialGhost_118_SyncCell<[u8; 512]> as *mut SpecialGhost_118_SyncCell<[u8; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShadowShapes_120_SyncCell<T>(T);
impl<T> std::ops::Deref for ShadowShapes_120_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShadowShapes_120_SyncCell<T> {}
unsafe impl<T> Send for ShadowShapes_120_SyncCell<T> {}

unsafe fn __static_init_ShadowShapes_120() -> ShadowShapes_120_SyncCell<*const c_void> {
    ShadowShapes_120_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static ShadowShapes_120: std::sync::OnceLock<ShadowShapes_120_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShadowShapes_120_get() -> &'static *const c_void {
    &ShadowShapes_120.get_or_init(|| unsafe { __static_init_ShadowShapes_120() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShadowShapes_120_get_mut() -> &'static mut *const c_void {
    let cell = ShadowShapes_120.get_or_init(|| unsafe { __static_init_ShadowShapes_120() });
    &mut (*(cell as *const ShadowShapes_120_SyncCell<*const c_void> as *mut ShadowShapes_120_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShadowTrans_121_SyncCell<T>(T);
impl<T> std::ops::Deref for ShadowTrans_121_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShadowTrans_121_SyncCell<T> {}
unsafe impl<T> Send for ShadowTrans_121_SyncCell<T> {}

unsafe fn __static_init_ShadowTrans_121() -> ShadowTrans_121_SyncCell<[u8; 1280]> {
    ShadowTrans_121_SyncCell(unsafe {  [0_u8; 1280] 
    })
}

/// The static, initialised exactly once.
pub static ShadowTrans_121: std::sync::OnceLock<ShadowTrans_121_SyncCell<[u8; 1280]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShadowTrans_121_get() -> &'static [u8; 1280] {
    &ShadowTrans_121.get_or_init(|| unsafe { __static_init_ShadowTrans_121() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShadowTrans_121_get_mut() -> &'static mut [u8; 1280] {
    let cell = ShadowTrans_121.get_or_init(|| unsafe { __static_init_ShadowTrans_121() });
    &mut (*(cell as *const ShadowTrans_121_SyncCell<[u8; 1280]> as *mut ShadowTrans_121_SyncCell<[u8; 1280]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CellRedraw_122_SyncCell<T>(T);
impl<T> std::ops::Deref for CellRedraw_122_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CellRedraw_122_SyncCell<T> {}
unsafe impl<T> Send for CellRedraw_122_SyncCell<T> {}

unsafe fn __static_init_CellRedraw_122() -> CellRedraw_122_SyncCell<BooleanVectorClass> {
    CellRedraw_122_SyncCell(unsafe { 
        {
            let mut __v: BooleanVectorClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static CellRedraw_122: std::sync::OnceLock<CellRedraw_122_SyncCell<BooleanVectorClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CellRedraw_122_get() -> &'static BooleanVectorClass {
    &CellRedraw_122.get_or_init(|| unsafe { __static_init_CellRedraw_122() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CellRedraw_122_get_mut() -> &'static mut BooleanVectorClass {
    let cell = CellRedraw_122.get_or_init(|| unsafe { __static_init_CellRedraw_122() });
    &mut (*(cell as *const CellRedraw_122_SyncCell<BooleanVectorClass> as *mut CellRedraw_122_SyncCell<BooleanVectorClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TacButton_119_SyncCell<T>(T);
impl<T> std::ops::Deref for TacButton_119_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TacButton_119_SyncCell<T> {}
unsafe impl<T> Send for TacButton_119_SyncCell<T> {}

unsafe fn __static_init_TacButton_119() -> TacButton_119_SyncCell<DisplayClass_TacticalClass> {
    TacButton_119_SyncCell(unsafe { 
        {
            let mut __v: DisplayClass_TacticalClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static TacButton_119: std::sync::OnceLock<TacButton_119_SyncCell<DisplayClass_TacticalClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TacButton_119_get() -> &'static DisplayClass_TacticalClass {
    &TacButton_119.get_or_init(|| unsafe { __static_init_TacButton_119() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TacButton_119_get_mut() -> &'static mut DisplayClass_TacticalClass {
    let cell = TacButton_119.get_or_init(|| unsafe { __static_init_TacButton_119() });
    &mut (*(cell as *const TacButton_119_SyncCell<DisplayClass_TacticalClass> as *mut TacButton_119_SyncCell<DisplayClass_TacticalClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IgnoreViewConstraints_123_SyncCell<T>(T);
impl<T> std::ops::Deref for IgnoreViewConstraints_123_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IgnoreViewConstraints_123_SyncCell<T> {}
unsafe impl<T> Send for IgnoreViewConstraints_123_SyncCell<T> {}

unsafe fn __static_init_IgnoreViewConstraints_123() -> IgnoreViewConstraints_123_SyncCell<bool> {
    IgnoreViewConstraints_123_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static IgnoreViewConstraints_123: std::sync::OnceLock<IgnoreViewConstraints_123_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IgnoreViewConstraints_123_get() -> &'static bool {
    &IgnoreViewConstraints_123.get_or_init(|| unsafe { __static_init_IgnoreViewConstraints_123() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IgnoreViewConstraints_123_get_mut() -> &'static mut bool {
    let cell = IgnoreViewConstraints_123.get_or_init(|| unsafe { __static_init_IgnoreViewConstraints_123() });
    &mut (*(cell as *const IgnoreViewConstraints_123_SyncCell<bool> as *mut IgnoreViewConstraints_123_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TEX_X_223_SyncCell<T>(T);
impl<T> std::ops::Deref for TEX_X_223_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TEX_X_223_SyncCell<T> {}
unsafe impl<T> Send for TEX_X_223_SyncCell<T> {}

unsafe fn __static_init_TEX_X_223() -> TEX_X_223_SyncCell<i32> {
    TEX_X_223_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static TEX_X_223: std::sync::OnceLock<TEX_X_223_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TEX_X_223_get() -> &'static i32 {
    &TEX_X_223.get_or_init(|| unsafe { __static_init_TEX_X_223() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TEX_X_223_get_mut() -> &'static mut i32 {
    let cell = TEX_X_223.get_or_init(|| unsafe { __static_init_TEX_X_223() });
    &mut (*(cell as *const TEX_X_223_SyncCell<i32> as *mut TEX_X_223_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TEX_Y_224_SyncCell<T>(T);
impl<T> std::ops::Deref for TEX_Y_224_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TEX_Y_224_SyncCell<T> {}
unsafe impl<T> Send for TEX_Y_224_SyncCell<T> {}

unsafe fn __static_init_TEX_Y_224() -> TEX_Y_224_SyncCell<i32> {
    TEX_Y_224_SyncCell(unsafe {  6 
    })
}

/// The static, initialised exactly once.
pub static TEX_Y_224: std::sync::OnceLock<TEX_Y_224_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TEX_Y_224_get() -> &'static i32 {
    &TEX_Y_224.get_or_init(|| unsafe { __static_init_TEX_Y_224() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TEX_Y_224_get_mut() -> &'static mut i32 {
    let cell = TEX_Y_224.get_or_init(|| unsafe { __static_init_TEX_Y_224() });
    &mut (*(cell as *const TEX_Y_224_SyncCell<i32> as *mut TEX_Y_224_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TEX_W_225_SyncCell<T>(T);
impl<T> std::ops::Deref for TEX_W_225_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TEX_W_225_SyncCell<T> {}
unsafe impl<T> Send for TEX_W_225_SyncCell<T> {}

unsafe fn __static_init_TEX_W_225() -> TEX_W_225_SyncCell<i32> {
    TEX_W_225_SyncCell(unsafe {  14 
    })
}

/// The static, initialised exactly once.
pub static TEX_W_225: std::sync::OnceLock<TEX_W_225_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TEX_W_225_get() -> &'static i32 {
    &TEX_W_225.get_or_init(|| unsafe { __static_init_TEX_W_225() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TEX_W_225_get_mut() -> &'static mut i32 {
    let cell = TEX_W_225.get_or_init(|| unsafe { __static_init_TEX_W_225() });
    &mut (*(cell as *const TEX_W_225_SyncCell<i32> as *mut TEX_W_225_SyncCell<i32>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MouseCols_226_SyncCell<T>(T);
impl<T> std::ops::Deref for MouseCols_226_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MouseCols_226_SyncCell<T> {}
unsafe impl<T> Send for MouseCols_226_SyncCell<T> {}

unsafe fn __static_init_MouseCols_226() -> MouseCols_226_SyncCell<[TLucentType; 4]> {
    MouseCols_226_SyncCell(unsafe { 
        [
            TLucentType {
                Source: (ColorType_BLACK as i32),
                Dest: (ColorType_BLACK as i32),
                Translucency: 110,
                Padding: 0,
            },
            TLucentType {
                Source: (ColorType_WHITE as i32),
                Dest: (ColorType_WHITE as i32),
                Translucency: 110,
                Padding: 0,
            },
            TLucentType {
                Source: (ColorType_LTGREY as i32),
                Dest: (ColorType_LTGREY as i32),
                Translucency: 110,
                Padding: 0,
            },
            TLucentType {
                Source: (ColorType_GREY as i32),
                Dest: (ColorType_GREY as i32),
                Translucency: 110,
                Padding: 0,
            },
        ]
    
    })
}

/// The static, initialised exactly once.
pub static MouseCols_226: std::sync::OnceLock<MouseCols_226_SyncCell<[TLucentType; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MouseCols_226_get() -> &'static [TLucentType; 4] {
    &MouseCols_226.get_or_init(|| unsafe { __static_init_MouseCols_226() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MouseCols_226_get_mut() -> &'static mut [TLucentType; 4] {
    let cell = MouseCols_226.get_or_init(|| unsafe { __static_init_MouseCols_226() });
    &mut (*(cell as *const MouseCols_226_SyncCell<[TLucentType; 4]> as *mut MouseCols_226_SyncCell<[TLucentType; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MagicCols_227_SyncCell<T>(T);
impl<T> std::ops::Deref for MagicCols_227_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MagicCols_227_SyncCell<T> {}
unsafe impl<T> Send for MagicCols_227_SyncCell<T> {}

unsafe fn __static_init_MagicCols_227() -> MagicCols_227_SyncCell<[TLucentType; 13]> {
    MagicCols_227_SyncCell(unsafe { 
        [
            TLucentType {
                Source: 32,
                Dest: 32,
                Translucency: 110,
                Padding: 0,
            },
            TLucentType {
                Source: 33,
                Dest: 33,
                Translucency: 110,
                Padding: 0,
            },
            TLucentType {
                Source: 34,
                Dest: 34,
                Translucency: 110,
                Padding: 0,
            },
            TLucentType {
                Source: 35,
                Dest: 35,
                Translucency: 110,
                Padding: 0,
            },
            TLucentType {
                Source: 36,
                Dest: 36,
                Translucency: 110,
                Padding: 0,
            },
            TLucentType {
                Source: 37,
                Dest: 37,
                Translucency: 110,
                Padding: 0,
            },
            TLucentType {
                Source: 38,
                Dest: 38,
                Translucency: 110,
                Padding: 0,
            },
            TLucentType {
                Source: 39,
                Dest: 39,
                Translucency: 110,
                Padding: 0,
            },
            TLucentType {
                Source: (ColorType_BLACK as i32),
                Dest: (ColorType_BLACK as i32),
                Translucency: 200,
                Padding: 0,
            },
            TLucentType {
                Source: (ColorType_WHITE as i32),
                Dest: (ColorType_BLACK as i32),
                Translucency: 40,
                Padding: 0,
            },
            TLucentType {
                Source: (ColorType_LTGREY as i32),
                Dest: (ColorType_BLACK as i32),
                Translucency: 80,
                Padding: 0,
            },
            TLucentType {
                Source: (ColorType_GREY as i32),
                Dest: (ColorType_BLACK as i32),
                Translucency: 140,
                Padding: 0,
            },
            TLucentType {
                Source: (ColorType_LTGREEN as i32),
                Dest: (ColorType_BLACK as i32),
                Translucency: 130,
                Padding: 0,
            },
        ]
    
    })
}

/// The static, initialised exactly once.
pub static MagicCols_227: std::sync::OnceLock<MagicCols_227_SyncCell<[TLucentType; 13]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MagicCols_227_get() -> &'static [TLucentType; 13] {
    &MagicCols_227.get_or_init(|| unsafe { __static_init_MagicCols_227() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MagicCols_227_get_mut() -> &'static mut [TLucentType; 13] {
    let cell = MagicCols_227.get_or_init(|| unsafe { __static_init_MagicCols_227() });
    &mut (*(cell as *const MagicCols_227_SyncCell<[TLucentType; 13]> as *mut MagicCols_227_SyncCell<[TLucentType; 13]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WhiteCols_228_SyncCell<T>(T);
impl<T> std::ops::Deref for WhiteCols_228_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WhiteCols_228_SyncCell<T> {}
unsafe impl<T> Send for WhiteCols_228_SyncCell<T> {}

unsafe fn __static_init_WhiteCols_228() -> WhiteCols_228_SyncCell<[TLucentType; 1]> {
    WhiteCols_228_SyncCell(unsafe { 
        [TLucentType {
            Source: 1,
            Dest: (ColorType_WHITE as i32),
            Translucency: 80,
            Padding: 0,
        }]
    
    })
}

/// The static, initialised exactly once.
pub static WhiteCols_228: std::sync::OnceLock<WhiteCols_228_SyncCell<[TLucentType; 1]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WhiteCols_228_get() -> &'static [TLucentType; 1] {
    &WhiteCols_228.get_or_init(|| unsafe { __static_init_WhiteCols_228() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WhiteCols_228_get_mut() -> &'static mut [TLucentType; 1] {
    let cell = WhiteCols_228.get_or_init(|| unsafe { __static_init_WhiteCols_228() });
    &mut (*(cell as *const WhiteCols_228_SyncCell<[TLucentType; 1]> as *mut WhiteCols_228_SyncCell<[TLucentType; 1]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShadowCols_229_SyncCell<T>(T);
impl<T> std::ops::Deref for ShadowCols_229_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShadowCols_229_SyncCell<T> {}
unsafe impl<T> Send for ShadowCols_229_SyncCell<T> {}

unsafe fn __static_init_ShadowCols_229() -> ShadowCols_229_SyncCell<[TLucentType; 4]> {
    ShadowCols_229_SyncCell(unsafe { 
        [
            TLucentType {
                Source: ((ColorType_WHITE as i32) + (1)),
                Dest: (ColorType_BLACK as i32),
                Translucency: 130,
                Padding: 0,
            },
            TLucentType {
                Source: (ColorType_WHITE as i32),
                Dest: (ColorType_BLACK as i32),
                Translucency: 170,
                Padding: 0,
            },
            TLucentType {
                Source: (ColorType_LTGREY as i32),
                Dest: (ColorType_BLACK as i32),
                Translucency: 250,
                Padding: 0,
            },
            TLucentType {
                Source: (ColorType_GREY as i32),
                Dest: (ColorType_BLACK as i32),
                Translucency: 250,
                Padding: 0,
            },
        ]
    
    })
}

/// The static, initialised exactly once.
pub static ShadowCols_229: std::sync::OnceLock<ShadowCols_229_SyncCell<[TLucentType; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShadowCols_229_get() -> &'static [TLucentType; 4] {
    &ShadowCols_229.get_or_init(|| unsafe { __static_init_ShadowCols_229() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShadowCols_229_get_mut() -> &'static mut [TLucentType; 4] {
    let cell = ShadowCols_229.get_or_init(|| unsafe { __static_init_ShadowCols_229() });
    &mut (*(cell as *const ShadowCols_229_SyncCell<[TLucentType; 4]> as *mut ShadowCols_229_SyncCell<[TLucentType; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UShadowCols_230_SyncCell<T>(T);
impl<T> std::ops::Deref for UShadowCols_230_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UShadowCols_230_SyncCell<T> {}
unsafe impl<T> Send for UShadowCols_230_SyncCell<T> {}

unsafe fn __static_init_UShadowCols_230() -> UShadowCols_230_SyncCell<[TLucentType; 1]> {
    UShadowCols_230_SyncCell(unsafe { 
        [TLucentType {
            Source: (ColorType_LTGREEN as i32),
            Dest: (ColorType_BLACK as i32),
            Translucency: 130,
            Padding: 0,
        }]
    
    })
}

/// The static, initialised exactly once.
pub static UShadowCols_230: std::sync::OnceLock<UShadowCols_230_SyncCell<[TLucentType; 1]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UShadowCols_230_get() -> &'static [TLucentType; 1] {
    &UShadowCols_230.get_or_init(|| unsafe { __static_init_UShadowCols_230() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UShadowCols_230_get_mut() -> &'static mut [TLucentType; 1] {
    let cell = UShadowCols_230.get_or_init(|| unsafe { __static_init_UShadowCols_230() });
    &mut (*(cell as *const UShadowCols_230_SyncCell<[TLucentType; 1]> as *mut UShadowCols_230_SyncCell<[TLucentType; 1]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UShadowColsAir_231_SyncCell<T>(T);
impl<T> std::ops::Deref for UShadowColsAir_231_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UShadowColsAir_231_SyncCell<T> {}
unsafe impl<T> Send for UShadowColsAir_231_SyncCell<T> {}

unsafe fn __static_init_UShadowColsAir_231() -> UShadowColsAir_231_SyncCell<[TLucentType; 1]> {
    UShadowColsAir_231_SyncCell(unsafe { 
        [TLucentType {
            Source: (ColorType_LTGREEN as i32),
            Dest: (ColorType_WHITE as i32),
            Translucency: 0,
            Padding: 0,
        }]
    
    })
}

/// The static, initialised exactly once.
pub static UShadowColsAir_231: std::sync::OnceLock<UShadowColsAir_231_SyncCell<[TLucentType; 1]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UShadowColsAir_231_get() -> &'static [TLucentType; 1] {
    &UShadowColsAir_231.get_or_init(|| unsafe { __static_init_UShadowColsAir_231() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UShadowColsAir_231_get_mut() -> &'static mut [TLucentType; 1] {
    let cell = UShadowColsAir_231.get_or_init(|| unsafe { __static_init_UShadowColsAir_231() });
    &mut (*(cell as *const UShadowColsAir_231_SyncCell<[TLucentType; 1]> as *mut UShadowColsAir_231_SyncCell<[TLucentType; 1]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UShadowColsSnow_232_SyncCell<T>(T);
impl<T> std::ops::Deref for UShadowColsSnow_232_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UShadowColsSnow_232_SyncCell<T> {}
unsafe impl<T> Send for UShadowColsSnow_232_SyncCell<T> {}

unsafe fn __static_init_UShadowColsSnow_232() -> UShadowColsSnow_232_SyncCell<[TLucentType; 1]> {
    UShadowColsSnow_232_SyncCell(unsafe { 
        [TLucentType {
            Source: (ColorType_LTGREEN as i32),
            Dest: (ColorType_BLACK as i32),
            Translucency: 75,
            Padding: 0,
        }]
    
    })
}

/// The static, initialised exactly once.
pub static UShadowColsSnow_232: std::sync::OnceLock<UShadowColsSnow_232_SyncCell<[TLucentType; 1]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UShadowColsSnow_232_get() -> &'static [TLucentType; 1] {
    &UShadowColsSnow_232.get_or_init(|| unsafe { __static_init_UShadowColsSnow_232() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UShadowColsSnow_232_get_mut() -> &'static mut [TLucentType; 1] {
    let cell = UShadowColsSnow_232.get_or_init(|| unsafe { __static_init_UShadowColsSnow_232() });
    &mut (*(cell as *const UShadowColsSnow_232_SyncCell<[TLucentType; 1]> as *mut UShadowColsSnow_232_SyncCell<[TLucentType; 1]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _list_234_SyncCell<T>(T);
impl<T> std::ops::Deref for _list_234_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _list_234_SyncCell<T> {}
unsafe impl<T> Send for _list_234_SyncCell<T> {}

unsafe fn __static_init__list_234() -> _list_234_SyncCell<[i16; 60]> {
    _list_234_SyncCell(unsafe {  [0_i16; 60] 
    })
}

/// The static, initialised exactly once.
pub static _list_234: std::sync::OnceLock<_list_234_SyncCell<[i16; 60]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _list_234_get() -> &'static [i16; 60] {
    &_list_234.get_or_init(|| unsafe { __static_init__list_234() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _list_234_get_mut() -> &'static mut [i16; 60] {
    let cell = _list_234.get_or_init(|| unsafe { __static_init__list_234() });
    &mut (*(cell as *const _list_234_SyncCell<[i16; 60]> as *mut _list_234_SyncCell<[i16; 60]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _list_235_SyncCell<T>(T);
impl<T> std::ops::Deref for _list_235_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _list_235_SyncCell<T> {}
unsafe impl<T> Send for _list_235_SyncCell<T> {}

unsafe fn __static_init__list_235() -> _list_235_SyncCell<[i16; 50]> {
    _list_235_SyncCell(unsafe {  [0_i16; 50] 
    })
}

/// The static, initialised exactly once.
pub static _list_235: std::sync::OnceLock<_list_235_SyncCell<[i16; 50]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _list_235_get() -> &'static [i16; 50] {
    &_list_235.get_or_init(|| unsafe { __static_init__list_235() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _list_235_get_mut() -> &'static mut [i16; 50] {
    let cell = _list_235.get_or_init(|| unsafe { __static_init__list_235() });
    &mut (*(cell as *const _list_235_SyncCell<[i16; 50]> as *mut _list_235_SyncCell<[i16; 50]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _shadow_236_SyncCell<T>(T);
impl<T> std::ops::Deref for _shadow_236_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _shadow_236_SyncCell<T> {}
unsafe impl<T> Send for _shadow_236_SyncCell<T> {}

unsafe fn __static_init__shadow_236() -> _shadow_236_SyncCell<[c_char; 256]> {
    _shadow_236_SyncCell(unsafe { 
        [
            (-1_i32 as c_char),
            (33 as c_char),
            (2 as c_char),
            (2 as c_char),
            (34 as c_char),
            (37 as c_char),
            (2 as c_char),
            (2 as c_char),
            (4 as c_char),
            (26 as c_char),
            (6 as c_char),
            (6 as c_char),
            (4 as c_char),
            (26 as c_char),
            (6 as c_char),
            (6 as c_char),
            (35 as c_char),
            (45 as c_char),
            (17 as c_char),
            (17 as c_char),
            (38 as c_char),
            (41 as c_char),
            (17 as c_char),
            (17 as c_char),
            (4 as c_char),
            (26 as c_char),
            (6 as c_char),
            (6 as c_char),
            (4 as c_char),
            (26 as c_char),
            (6 as c_char),
            (6 as c_char),
            (8 as c_char),
            (21 as c_char),
            (10 as c_char),
            (10 as c_char),
            (27 as c_char),
            (31 as c_char),
            (10 as c_char),
            (10 as c_char),
            (12 as c_char),
            (23 as c_char),
            (14 as c_char),
            (14 as c_char),
            (12 as c_char),
            (23 as c_char),
            (14 as c_char),
            (14 as c_char),
            (8 as c_char),
            (21 as c_char),
            (10 as c_char),
            (10 as c_char),
            (27 as c_char),
            (31 as c_char),
            (10 as c_char),
            (10 as c_char),
            (12 as c_char),
            (23 as c_char),
            (14 as c_char),
            (14 as c_char),
            (12 as c_char),
            (23 as c_char),
            (14 as c_char),
            (14 as c_char),
            (32 as c_char),
            (36 as c_char),
            (25 as c_char),
            (25 as c_char),
            (44 as c_char),
            (40 as c_char),
            (25 as c_char),
            (25 as c_char),
            (19 as c_char),
            (30 as c_char),
            (20 as c_char),
            (20 as c_char),
            (19 as c_char),
            (30 as c_char),
            (20 as c_char),
            (20 as c_char),
            (39 as c_char),
            (43 as c_char),
            (29 as c_char),
            (29 as c_char),
            (42 as c_char),
            (46 as c_char),
            (29 as c_char),
            (29 as c_char),
            (19 as c_char),
            (30 as c_char),
            (20 as c_char),
            (20 as c_char),
            (19 as c_char),
            (30 as c_char),
            (20 as c_char),
            (20 as c_char),
            (8 as c_char),
            (21 as c_char),
            (10 as c_char),
            (10 as c_char),
            (27 as c_char),
            (31 as c_char),
            (10 as c_char),
            (10 as c_char),
            (12 as c_char),
            (23 as c_char),
            (14 as c_char),
            (14 as c_char),
            (12 as c_char),
            (23 as c_char),
            (14 as c_char),
            (14 as c_char),
            (8 as c_char),
            (21 as c_char),
            (10 as c_char),
            (10 as c_char),
            (27 as c_char),
            (31 as c_char),
            (10 as c_char),
            (10 as c_char),
            (12 as c_char),
            (23 as c_char),
            (14 as c_char),
            (14 as c_char),
            (12 as c_char),
            (23 as c_char),
            (14 as c_char),
            (14 as c_char),
            (1 as c_char),
            (1 as c_char),
            (3 as c_char),
            (3 as c_char),
            (16 as c_char),
            (16 as c_char),
            (3 as c_char),
            (3 as c_char),
            (5 as c_char),
            (5 as c_char),
            (7 as c_char),
            (7 as c_char),
            (5 as c_char),
            (5 as c_char),
            (7 as c_char),
            (7 as c_char),
            (24 as c_char),
            (24 as c_char),
            (18 as c_char),
            (18 as c_char),
            (28 as c_char),
            (28 as c_char),
            (18 as c_char),
            (18 as c_char),
            (5 as c_char),
            (5 as c_char),
            (7 as c_char),
            (7 as c_char),
            (5 as c_char),
            (5 as c_char),
            (7 as c_char),
            (7 as c_char),
            (9 as c_char),
            (9 as c_char),
            (11 as c_char),
            (11 as c_char),
            (22 as c_char),
            (22 as c_char),
            (11 as c_char),
            (11 as c_char),
            (13 as c_char),
            (13 as c_char),
            (-2_i32 as c_char),
            (-2_i32 as c_char),
            (13 as c_char),
            (13 as c_char),
            (-2_i32 as c_char),
            (-2_i32 as c_char),
            (9 as c_char),
            (9 as c_char),
            (11 as c_char),
            (11 as c_char),
            (22 as c_char),
            (22 as c_char),
            (11 as c_char),
            (11 as c_char),
            (13 as c_char),
            (13 as c_char),
            (-2_i32 as c_char),
            (-2_i32 as c_char),
            (13 as c_char),
            (13 as c_char),
            (-2_i32 as c_char),
            (-2_i32 as c_char),
            (1 as c_char),
            (1 as c_char),
            (3 as c_char),
            (3 as c_char),
            (16 as c_char),
            (16 as c_char),
            (3 as c_char),
            (3 as c_char),
            (5 as c_char),
            (5 as c_char),
            (7 as c_char),
            (7 as c_char),
            (5 as c_char),
            (5 as c_char),
            (7 as c_char),
            (7 as c_char),
            (24 as c_char),
            (24 as c_char),
            (18 as c_char),
            (18 as c_char),
            (28 as c_char),
            (28 as c_char),
            (18 as c_char),
            (18 as c_char),
            (5 as c_char),
            (5 as c_char),
            (7 as c_char),
            (7 as c_char),
            (5 as c_char),
            (5 as c_char),
            (7 as c_char),
            (7 as c_char),
            (9 as c_char),
            (9 as c_char),
            (11 as c_char),
            (11 as c_char),
            (22 as c_char),
            (22 as c_char),
            (11 as c_char),
            (11 as c_char),
            (13 as c_char),
            (13 as c_char),
            (-2_i32 as c_char),
            (-2_i32 as c_char),
            (13 as c_char),
            (13 as c_char),
            (-2_i32 as c_char),
            (-2_i32 as c_char),
            (9 as c_char),
            (9 as c_char),
            (11 as c_char),
            (11 as c_char),
            (22 as c_char),
            (22 as c_char),
            (11 as c_char),
            (11 as c_char),
            (13 as c_char),
            (13 as c_char),
            (-2_i32 as c_char),
            (-2_i32 as c_char),
            (13 as c_char),
            (13 as c_char),
            (-2_i32 as c_char),
            (-2_i32 as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _shadow_236: std::sync::OnceLock<_shadow_236_SyncCell<[c_char; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _shadow_236_get() -> &'static [c_char; 256] {
    &_shadow_236.get_or_init(|| unsafe { __static_init__shadow_236() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _shadow_236_get_mut() -> &'static mut [c_char; 256] {
    let cell = _shadow_236.get_or_init(|| unsafe { __static_init__shadow_236() });
    &mut (*(cell as *const _shadow_236_SyncCell<[c_char; 256]> as *mut _shadow_236_SyncCell<[c_char; 256]>)).0
}

pub unsafe fn should_exclude_from_selection_237(mut obj: *mut ObjectClass) -> bool {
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
        if (((flags)
            & (((((*LEFTPRESS_8_get_mut())
                | (*LEFTRELEASE_10_get_mut()))
                | (*RIGHTPRESS_12_get_mut()))
                | (*RIGHTRELEASE_14_get_mut()))
                as u32))
            != 0)
        {
            x = (*(*Keyboard_96_get_mut())).MouseQX;
            y = (*(*Keyboard_96_get_mut())).MouseQY;
        } else {
            x = (unsafe { Get_Mouse_X_163() });
            y = (unsafe { Get_Mouse_Y_164() });
        }
        let mut edge: bool = (((((y) == (0)) || ((x) == (0)))
            || ((x)
                == ((unsafe {
                    GraphicBufferClass::Get_Width(
                        &raw const (*SeenBuff_68_get_mut()),
                    )
                }) - (1))))
            || ((y)
                == ((unsafe {
                    GraphicBufferClass::Get_Height(
                        &raw const (*SeenBuff_68_get_mut()),
                    )
                }) - (1))));
        let mut coord: u32 = (unsafe {
            DisplayClass::Pixel_To_Coord(
                &raw const (*Map_124_get_mut()),
                x,
                y,
            )
        });
        let mut cell: i16 = (unsafe { Coord_Cell_33(coord) });
        if (coord != 0) {
            shadow =
                ((!(unsafe {
                    CellClass::Is_Mapped(
                        &raw const (*(unsafe {
                            MapClass::operator_index_26(
                                &raw mut (*(Map_124_get_mut() as *mut DisplayClass as *mut MapClass)),
                                cell,
                            )
                        })),
                        (*PlayerPtr_56_get_mut()),
                    )
                })) && (!(*Debug_Unshroud_84_get_mut())));
            x -= (*Map_124_get_mut()).TacPixelX;
            y -= (*Map_124_get_mut()).TacPixelY;
            if ((cell as i32)
                != ((*Map_124_get_mut()).ZoneCell as i32))
            {
                (unsafe {
                    DisplayClass::Set_Cursor_Pos(
                        &raw mut (*Map_124_get_mut()),
                        cell,
                    )
                });
            }
            if !(shadow) {
                object = (unsafe {
                    MapClass::Close_Object(
                        &raw const (*(Map_124_get_mut() as *mut DisplayClass as *const MapClass)),
                        coord,
                    )
                });
                if ((!((object).is_null()))
                    && (unsafe { ObjectClass::Is_Techno(&raw const (*(object).cast_const())) }))
                    && (unsafe {
                        TechnoClass::Is_Cloaked_3(
                            &raw const (*(object as *mut TechnoClass).cast_const()),
                            (*PlayerPtr_56_get_mut()),
                            true,
                        )
                    })
                {
                    object = std::ptr::null_mut();
                }
            }
            if ((unsafe {
                DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                    &raw const (*CurrentObject_63_get_mut()),
                )
            }) != 0)
            {
                if !((object).is_null()) {
                    action = (unsafe { Best_Object_Action_238((object).cast_const()) });
                } else {
                    action = (unsafe { Best_Object_Action_239(cell) });
                }
            } else {
                if (!(object).is_null())
                    && ((*(unsafe { ObjectClass::Class_Of(&raw const (*(object).cast_const())) }))
                        .IsSelectable)
                {
                    action = ActionType_ACTION_SELECT;
                }
                if ((*Map_124_get_mut()).IsRepairMode != 0) {
                    if ((!(object).is_null())
                        && (((unsafe { ObjectClass::Owner(&raw const (*(object).cast_const())) })
                            as i32)
                            == ((*(*(*PlayerPtr_56_get_mut()))
                                .Class)
                                .House as i32)))
                        && (unsafe { ObjectClass::Can_Repair(&raw const (*(object).cast_const())) })
                    {
                        action = ActionType_ACTION_REPAIR;
                    } else {
                        action = ActionType_ACTION_NO_REPAIR;
                    }
                }
                if ((*Map_124_get_mut()).IsSellMode != 0) {
                    if ((!(object).is_null())
                        && (((unsafe { ObjectClass::Owner(&raw const (*(object).cast_const())) })
                            as i32)
                            == ((*(*(*PlayerPtr_56_get_mut()))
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
                                &raw mut (*(Map_124_get_mut() as *mut DisplayClass as *mut MapClass)),
                                cell,
                            )
                        }))
                        .Overlay as i32)
                            != (OverlayType_OVERLAY_NONE as i32))
                            && ((*(unsafe {
                                OverlayTypeClass::As_Reference(
                                    (*(unsafe {
                                        MapClass::operator_index_26(
                                            &raw mut (*(Map_124_get_mut() as *mut DisplayClass as *mut MapClass)),
                                            cell,
                                        )
                                    }))
                                    .Overlay,
                                )
                            }))
                            .IsWall))
                            && (((*(unsafe {
                                MapClass::operator_index_26(
                                    &raw mut (*(Map_124_get_mut() as *mut DisplayClass as *mut MapClass)),
                                    cell,
                                )
                            }))
                            .Owner as i32)
                                == ((*(*(*PlayerPtr_56_get_mut()))
                                .Class)
                                    .House as i32))
                        {
                            action = ActionType_ACTION_SELL;
                        } else {
                            action = ActionType_ACTION_NO_SELL;
                        }
                    }
                }
                if (((*Map_124_get_mut()).IsTargettingMode
                    as i32)
                    == (SpecialWeaponType_SPC_NUCLEAR_BOMB as i32))
                {
                    action = ActionType_ACTION_NUKE_BOMB;
                }
                if (((*Map_124_get_mut()).IsTargettingMode
                    as i32)
                    == (SpecialWeaponType_SPC_PARA_BOMB as i32))
                {
                    action = ActionType_ACTION_PARA_BOMB;
                }
                if (((*Map_124_get_mut()).IsTargettingMode
                    as i32)
                    == (SpecialWeaponType_SPC_PARA_INFANTRY as i32))
                {
                    action = ActionType_ACTION_PARA_INFANTRY;
                }
                if (((*Map_124_get_mut()).IsTargettingMode
                    as i32)
                    == (SpecialWeaponType_SPC_SPY_MISSION as i32))
                {
                    action = ActionType_ACTION_SPY_MISSION;
                }
                if (((*Map_124_get_mut()).IsTargettingMode
                    as i32)
                    == (SpecialWeaponType_SPC_IRON_CURTAIN as i32))
                {
                    action = ActionType_ACTION_IRON_CURTAIN;
                }
                if (((*Map_124_get_mut()).IsTargettingMode
                    as i32)
                    == (SpecialWeaponType_SPC_CHRONOSPHERE as i32))
                {
                    action = ActionType_ACTION_CHRONOSPHERE;
                }
                if (((*Map_124_get_mut()).IsTargettingMode
                    as i32)
                    == ((SpecialWeaponType_SPC_COUNT) as i32))
                {
                    action = ActionType_ACTION_CHRONO2;
                    if shadow {
                        action = ActionType_ACTION_NOMOVE;
                    }
                    let mut tobject: *const ObjectClass = (unsafe {
                        As_Object_177(
                            (*(*PlayerPtr_56_get_mut()))
                                .UnitToTeleport,
                        )
                    })
                    .cast_const();
                    if (!((tobject).is_null()))
                        && (unsafe { ObjectClass::Is_Techno(&raw const (*(tobject as *const ObjectClass))) })
                    {
                        let mut uobject: *const TechnoClass = (tobject as *const TechnoClass);
                        if !(unsafe { TechnoClass::Can_Teleport_Here(&raw const (*(uobject as *const TechnoClass)), cell) })
                        {
                            action = ActionType_ACTION_NOMOVE;
                        }
                    } else {
                        action = ActionType_ACTION_NOMOVE;
                        (*Map_124_get_mut())
                            .IsTargettingMode = SpecialWeaponType_SPC_NONE;
                    }
                }
                if !((*Map_124_get_mut()).PendingObject)
                    .is_null()
                {
                    action = ActionType_ACTION_NONE;
                }
            }
            if ((cell as i32)
                != ((*Map_124_get_mut()).ZoneCell as i32))
            {
                (unsafe {
                    DisplayClass::Set_Cursor_Pos(
                        &raw mut (*Map_124_get_mut()),
                        cell,
                    )
                });
            }
            if (((flags)
                & ((*RIGHTPRESS_12_get_mut()) as u32))
                != 0)
            {
                (unsafe {
                    DisplayClass::Mouse_Right_Press(
                        &raw mut (*Map_124_get_mut()),
                    )
                });
            }
            if (((flags) & ((*LEFTUP_11_get_mut()) as u32))
                != 0)
                && ((*Map_124_get_mut()).IsRubberBand != 0)
            {
                flags |= ((*LEFTRELEASE_10_get_mut()) as u32);
            }
            if !(edge) {
                if (((flags)
                    & ((*LEFTUP_11_get_mut()) as u32))
                    != 0)
                {
                    (unsafe {
                        DisplayClass::Mouse_Left_Up(
                            &raw mut (*Map_124_get_mut()),
                            cell,
                            shadow,
                            object,
                            action,
                            false,
                        )
                    });
                }
            }
            if (((flags)
                & ((*LEFTRELEASE_10_get_mut()) as u32))
                != 0)
            {
                (unsafe {
                    DisplayClass::Mouse_Left_Release(
                        &raw mut (*Map_124_get_mut()),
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
                    & ((*LEFTPRESS_8_get_mut()) as u32))
                    != 0)
            {
                (unsafe {
                    DisplayClass::Mouse_Left_Up(
                        &raw mut (*Map_124_get_mut()),
                        cell,
                        shadow,
                        object,
                        action,
                        false,
                    )
                });
                (unsafe {
                    DisplayClass::Mouse_Left_Press(
                        &raw mut (*Map_124_get_mut()),
                        x,
                        y,
                    )
                });
            }
            if (((flags) & ((*LEFTHELD_9_get_mut()) as u32))
                != 0)
            {
                (unsafe {
                    DisplayClass::Mouse_Left_Held(
                        &raw mut (*Map_124_get_mut()),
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
            & (((((*LEFTPRESS_8_get_mut())
                | (*LEFTRELEASE_10_get_mut()))
                | (*RIGHTPRESS_12_get_mut()))
                | (*RIGHTRELEASE_14_get_mut()))
                as u32))
            != 0)
        {
            x = (*(*Keyboard_96_get_mut())).MouseQX;
            y = (*(*Keyboard_96_get_mut())).MouseQY;
        } else {
            x = (unsafe { Get_Mouse_X_163() });
            y = (unsafe { Get_Mouse_Y_164() });
            if (((x) == (0)) || ((y) == (199))) || ((x) == (319)) {
                edge = true;
            }
        }
        let mut coord: u32 = (unsafe {
            DisplayClass::Pixel_To_Coord(
                &raw const (*Map_124_get_mut()),
                x,
                y,
            )
        });
        let mut cell: i16 = (unsafe { Coord_Cell_33(coord) });
        if (coord != 0) {
            let mut shadow: bool =
                ((!(unsafe {
                    CellClass::Is_Visible(
                        &raw const (*(unsafe {
                            MapClass::operator_index_26(
                                &raw mut (*(Map_124_get_mut() as *mut DisplayClass as *mut MapClass)),
                                cell,
                            )
                        })),
                        (*PlayerPtr_56_get_mut()),
                    )
                })) && (!(*Debug_Unshroud_84_get_mut())));
            x -= (*Map_124_get_mut()).TacPixelX;
            y -= (*Map_124_get_mut()).TacPixelY;
            if ((cell as i32)
                != ((*Map_124_get_mut()).ZoneCell as i32))
            {
                (unsafe {
                    DisplayClass::Set_Cursor_Pos(
                        &raw mut (*Map_124_get_mut()),
                        cell,
                    )
                });
            }
            let mut object: *mut ObjectClass = std::ptr::null_mut();
            if !(shadow) {
                object = (unsafe {
                    MapClass::Close_Object(
                        &raw const (*(Map_124_get_mut() as *mut DisplayClass as *const MapClass)),
                        coord,
                    )
                });
            }
            if !((object).is_null()) {
                let mut shiftdown: bool =
                    (unsafe { DLL_Export_Get_Input_Key_State_171(KeyNumType_KN_LSHIFT) });
                if shiftdown {
                    (unsafe {
                        DisplayClass::Mouse_Left_Release(
                            &raw mut (*Map_124_get_mut()),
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
                            &raw mut (*Map_124_get_mut()),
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
                (unsafe { Unselect_All_187() });
            }
        }
        return 0;
    }
pub unsafe fn Command_Object(this: *mut Self, mut flags: u32, key: *mut KeyNumType) -> i32 {
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        let mut edge: bool = false;
        if (((flags)
            & (((((*LEFTPRESS_8_get_mut())
                | (*LEFTRELEASE_10_get_mut()))
                | (*RIGHTPRESS_12_get_mut()))
                | (*RIGHTRELEASE_14_get_mut()))
                as u32))
            != 0)
        {
            x = (*(*Keyboard_96_get_mut())).MouseQX;
            y = (*(*Keyboard_96_get_mut())).MouseQY;
        } else {
            x = (unsafe { Get_Mouse_X_163() });
            y = (unsafe { Get_Mouse_Y_164() });
            if (((x) == (0)) || ((y) == (199))) || ((x) == (319)) {
                edge = true;
            }
        }
        let mut coord: u32 = (unsafe {
            DisplayClass::Pixel_To_Coord(
                &raw const (*Map_124_get_mut()),
                x,
                y,
            )
        });
        let mut cell: i16 = (unsafe { Coord_Cell_33(coord) });
        let mut action: ActionType = ActionType_ACTION_NONE;
        if (coord != 0) {
            let mut shadow: bool =
                ((!(unsafe {
                    CellClass::Is_Mapped(
                        &raw const (*(unsafe {
                            MapClass::operator_index_26(
                                &raw mut (*(Map_124_get_mut() as *mut DisplayClass as *mut MapClass)),
                                cell,
                            )
                        })),
                        (*PlayerPtr_56_get_mut()),
                    )
                })) && (!(*Debug_Unshroud_84_get_mut())));
            x -= (*Map_124_get_mut()).TacPixelX;
            y -= (*Map_124_get_mut()).TacPixelY;
            if ((cell as i32)
                != ((*Map_124_get_mut()).ZoneCell as i32))
            {
                (unsafe {
                    DisplayClass::Set_Cursor_Pos(
                        &raw mut (*Map_124_get_mut()),
                        cell,
                    )
                });
            }
            let mut object: *mut ObjectClass = std::ptr::null_mut();
            if !(shadow) {
                object = (unsafe {
                    MapClass::Close_Object(
                        &raw const (*(Map_124_get_mut() as *mut DisplayClass as *const MapClass)),
                        coord,
                    )
                });
            }
            if ((unsafe {
                DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                    &raw const (*CurrentObject_63_get_mut()),
                )
            }) != 0)
            {
                if !(object).is_null() {
                    action = (unsafe { Best_Object_Action_238((object).cast_const()) });
                } else {
                    action = (unsafe { Best_Object_Action_239(cell) });
                }
            }
            if ((action as i32) != (ActionType_ACTION_SELECT as i32)) {
                (unsafe {
                    DisplayClass::Mouse_Left_Release(
                        &raw mut (*Map_124_get_mut()),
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
struct MAPPACK_241_SyncCell<T>(T);
impl<T> std::ops::Deref for MAPPACK_241_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MAPPACK_241_SyncCell<T> {}
unsafe impl<T> Send for MAPPACK_241_SyncCell<T> {}

unsafe fn __static_init_MAPPACK_241() -> MAPPACK_241_SyncCell<*const c_char> {
    MAPPACK_241_SyncCell(unsafe {  c"MapPack".as_ptr() 
    })
}

/// The static, initialised exactly once.
pub static MAPPACK_241: std::sync::OnceLock<MAPPACK_241_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MAPPACK_241_get() -> &'static *const c_char {
    &MAPPACK_241.get_or_init(|| unsafe { __static_init_MAPPACK_241() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MAPPACK_241_get_mut() -> &'static mut *const c_char {
    let cell = MAPPACK_241.get_or_init(|| unsafe { __static_init_MAPPACK_241() });
    &mut (*(cell as *const MAPPACK_241_SyncCell<*const c_char> as *mut MAPPACK_241_SyncCell<*const c_char>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NAME_242_SyncCell<T>(T);
impl<T> std::ops::Deref for NAME_242_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NAME_242_SyncCell<T> {}
unsafe impl<T> Send for NAME_242_SyncCell<T> {}

unsafe fn __static_init_NAME_242() -> NAME_242_SyncCell<*const c_char> {
    NAME_242_SyncCell(unsafe {  c"Map".as_ptr() 
    })
}

/// The static, initialised exactly once.
pub static NAME_242: std::sync::OnceLock<NAME_242_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NAME_242_get() -> &'static *const c_char {
    &NAME_242.get_or_init(|| unsafe { __static_init_NAME_242() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NAME_242_get_mut() -> &'static mut *const c_char {
    let cell = NAME_242.get_or_init(|| unsafe { __static_init_NAME_242() });
    &mut (*(cell as *const NAME_242_SyncCell<*const c_char> as *mut NAME_242_SyncCell<*const c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WAYNAME_243_SyncCell<T>(T);
impl<T> std::ops::Deref for WAYNAME_243_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WAYNAME_243_SyncCell<T> {}
unsafe impl<T> Send for WAYNAME_243_SyncCell<T> {}

unsafe fn __static_init_WAYNAME_243() -> WAYNAME_243_SyncCell<*const c_char> {
    WAYNAME_243_SyncCell(unsafe {  c"Waypoints".as_ptr() 
    })
}

/// The static, initialised exactly once.
pub static WAYNAME_243: std::sync::OnceLock<WAYNAME_243_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WAYNAME_243_get() -> &'static *const c_char {
    &WAYNAME_243.get_or_init(|| unsafe { __static_init_WAYNAME_243() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WAYNAME_243_get_mut() -> &'static mut *const c_char {
    let cell = WAYNAME_243.get_or_init(|| unsafe { __static_init_WAYNAME_243() });
    &mut (*(cell as *const WAYNAME_243_SyncCell<*const c_char> as *mut WAYNAME_243_SyncCell<*const c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CELLTRIG_244_SyncCell<T>(T);
impl<T> std::ops::Deref for CELLTRIG_244_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CELLTRIG_244_SyncCell<T> {}
unsafe impl<T> Send for CELLTRIG_244_SyncCell<T> {}

unsafe fn __static_init_CELLTRIG_244() -> CELLTRIG_244_SyncCell<*const c_char> {
    CELLTRIG_244_SyncCell(unsafe {  c"CellTriggers".as_ptr() 
    })
}

/// The static, initialised exactly once.
pub static CELLTRIG_244: std::sync::OnceLock<CELLTRIG_244_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CELLTRIG_244_get() -> &'static *const c_char {
    &CELLTRIG_244.get_or_init(|| unsafe { __static_init_CELLTRIG_244() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CELLTRIG_244_get_mut() -> &'static mut *const c_char {
    let cell = CELLTRIG_244.get_or_init(|| unsafe { __static_init_CELLTRIG_244() });
    &mut (*(cell as *const CELLTRIG_244_SyncCell<*const c_char> as *mut CELLTRIG_244_SyncCell<*const c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MAPPACK_245_SyncCell<T>(T);
impl<T> std::ops::Deref for MAPPACK_245_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MAPPACK_245_SyncCell<T> {}
unsafe impl<T> Send for MAPPACK_245_SyncCell<T> {}

unsafe fn __static_init_MAPPACK_245() -> MAPPACK_245_SyncCell<*const c_char> {
    MAPPACK_245_SyncCell(unsafe {  c"MapPack".as_ptr() 
    })
}

/// The static, initialised exactly once.
pub static MAPPACK_245: std::sync::OnceLock<MAPPACK_245_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MAPPACK_245_get() -> &'static *const c_char {
    &MAPPACK_245.get_or_init(|| unsafe { __static_init_MAPPACK_245() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MAPPACK_245_get_mut() -> &'static mut *const c_char {
    let cell = MAPPACK_245.get_or_init(|| unsafe { __static_init_MAPPACK_245() });
    &mut (*(cell as *const MAPPACK_245_SyncCell<*const c_char> as *mut MAPPACK_245_SyncCell<*const c_char>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _priority_actions_246_SyncCell<T>(T);
impl<T> std::ops::Deref for _priority_actions_246_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _priority_actions_246_SyncCell<T> {}
unsafe impl<T> Send for _priority_actions_246_SyncCell<T> {}

unsafe fn __static_init__priority_actions_246() -> _priority_actions_246_SyncCell<[ActionType; 7]> {
    _priority_actions_246_SyncCell(unsafe { 
        [
            ActionType_ACTION_ATTACK,
            ActionType_ACTION_ENTER,
            ActionType_ACTION_HEAL,
            ActionType_ACTION_REPAIR,
            ActionType_ACTION_SABOTAGE,
            ActionType_ACTION_CAPTURE,
            ActionType_ACTION_MOVE,
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _priority_actions_246: std::sync::OnceLock<_priority_actions_246_SyncCell<[ActionType; 7]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _priority_actions_246_get() -> &'static [ActionType; 7] {
    &_priority_actions_246.get_or_init(|| unsafe { __static_init__priority_actions_246() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _priority_actions_246_get_mut() -> &'static mut [ActionType; 7] {
    let cell = _priority_actions_246.get_or_init(|| unsafe { __static_init__priority_actions_246() });
    &mut (*(cell as *const _priority_actions_246_SyncCell<[ActionType; 7]> as *mut _priority_actions_246_SyncCell<[ActionType; 7]>)).0
}
pub unsafe fn get_action_priority_247(mut action: ActionType) -> i32 {
    {
        let mut i: i32 = 0;
        'loop_: while ((i as usize)
            < ((::std::mem::size_of::<[ActionType; 7]>() as usize)
                .wrapping_div((::std::mem::size_of::<ActionType>() as usize))))
        {
            'for_body: {
                if (((*_priority_actions_246_get_mut())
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
pub unsafe fn index_of_248(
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
pub unsafe fn Best_Object_With_ActionT_249(
    objects: *mut DynamicVectorClass_ObjectClass_ptr_,
    mut subject: *const ObjectClass,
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
                    if ((unsafe { index_of_248(&checked_types, type_) }) != (-1_i32)) {
                        break 'for_body;
                    }
                    (unsafe {
                        DynamicVectorClass_const_ObjectTypeClass_ptr_::Add(
                            &raw mut checked_types,
                            &type_,
                        )
                    });
                    let mut action: ActionType = (unsafe {
                        ObjectClass::What_Action_24(&raw const (*(object).cast_const()), subject)
                    });
                    let mut priority: i32 = (unsafe { get_action_priority_247(action) });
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
pub unsafe fn Best_Object_With_ActionT_250(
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
                    if ((unsafe { index_of_248(&checked_types, type_) }) != (-1_i32)) {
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
                    let mut priority: i32 = (unsafe { get_action_priority_247(action) });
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
pub unsafe fn Best_Object_With_Action_251(
    objects: *mut DynamicVectorClass_ObjectClass_ptr_,
    mut object: *const ObjectClass,
) -> *mut ObjectClass {
    return (unsafe { Best_Object_With_ActionT_249(objects, object) });
}
pub unsafe fn Best_Object_With_Action_252(
    objects: *mut DynamicVectorClass_ObjectClass_ptr_,
    mut cell: i16,
) -> *mut ObjectClass {
    return (unsafe { Best_Object_With_ActionT_250(objects, cell) });
}
pub unsafe fn Best_Object_Action_253(
    objects: *mut DynamicVectorClass_ObjectClass_ptr_,
    mut object: *const ObjectClass,
) -> ActionType {
    let mut obj: *mut ObjectClass = (unsafe { Best_Object_With_Action_251(objects, object) });
    return if (!((obj).is_null())) {
        (unsafe { ObjectClass::What_Action_24(&raw const (*(obj).cast_const()), object) })
    } else {
        ActionType_ACTION_NONE
    };
}
pub unsafe fn Best_Object_Action_254(
    objects: *mut DynamicVectorClass_ObjectClass_ptr_,
    mut cell: i16,
) -> ActionType {
    let mut obj: *mut ObjectClass = (unsafe { Best_Object_With_Action_252(objects, cell) });
    return if (!((obj).is_null())) {
        (unsafe { ObjectClass::What_Action_25(&raw const (*(obj).cast_const()), cell) })
    } else {
        ActionType_ACTION_NONE
    };
}
pub unsafe fn Best_Object_With_Action_255(mut object: *const ObjectClass) -> *mut ObjectClass {
    return (unsafe {
        Best_Object_With_Action_251(
            (unsafe {
                DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Raw_15(
                    &raw mut (*CurrentObject_63_get_mut()),
                )
            }),
            object,
        )
    });
}
pub unsafe fn Best_Object_With_Action_256(mut cell: i16) -> *mut ObjectClass {
    return (unsafe {
        Best_Object_With_Action_252(
            (unsafe {
                DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Raw_15(
                    &raw mut (*CurrentObject_63_get_mut()),
                )
            }),
            cell,
        )
    });
}
pub unsafe fn Best_Object_Action_238(mut object: *const ObjectClass) -> ActionType {
    return (unsafe {
        Best_Object_Action_253(
            (unsafe {
                DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Raw_15(
                    &raw mut (*CurrentObject_63_get_mut()),
                )
            }),
            object,
        )
    });
}
pub unsafe fn Best_Object_Action_239(mut cell: i16) -> ActionType {
    return (unsafe {
        Best_Object_Action_254(
            (unsafe {
                DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Raw_15(
                    &raw mut (*CurrentObject_63_get_mut()),
                )
            }),
            cell,
        )
    });
}
pub unsafe fn __cpp2rust_init_globals() {
    *LEFTPRESS_8_get();
    *LEFTHELD_9_get();
    *LEFTRELEASE_10_get();
    *LEFTUP_11_get();
    *RIGHTPRESS_12_get();
    *RIGHTHELD_13_get();
    *RIGHTRELEASE_14_get();
    *RIGHTUP_15_get();
    *KEYBOARD_INPUT_16_get();
    *SHAPE_NORMAL_17_get();
    *SHAPE_WIN_REL_18_get();
    *SHAPE_CENTER_19_get();
    *SHAPE_FADING_20_get();
    *SHAPE_GHOST_21_get();
    *VOX_DEPLOY_22_get();
    *WAYPT_HOME_23_get();
    *WAYPT_REINF_24_get();
    *WAYPT_SPECIAL_25_get();
    *WAYPT_COUNT_26_get();
    *TARGET_NONE_54_get();
    *Stub_MouseX_98_get();
    *Stub_MouseY_99_get();
    *Stub_ShiftDown_100_get();
    *Stub_TargetLegalFlag_101_get();
    *Stub_AsObjectPtr_102_get();
    *Stub_TypeInitCount_103_get();
    *Stub_TypeInitLast_125_get();
    *Stub_HideMouseCount_126_get();
    *Stub_ShowMouseCount_127_get();
    *Stub_SpeakCount_128_get();
    *Stub_SpeakLast_129_get();
    *Stub_GlyphXCount_130_get();
    *Stub_GlyphXChecksum_131_get();
    *Stub_ChangeWindowCount_132_get();
    *Stub_ChangeWindowLast_133_get();
    *Stub_ResetTheaterCount_134_get();
    *Stub_PaletteBuildCount_135_get();
    *Stub_RetrieveCount_136_get();
    *Stub_LastRetrieveName_137_get();
    *Stub_LoadAllocCount_138_get();
    *Stub_FindOrMakeCount_139_get();
    *Stub_UnselectAllCount_140_get();
    *Stub_BenchCounts_141_get();
    *Stub_RandomIndex_142_get();
    *Stub_RandomValues_143_get();
    *Stub_RandomValueCount_144_get();
    *Stub_StringWidthPerChar_145_get();
    *Stub_StringWidthOverride_146_get();
    *Stub_DrawShapeCount_147_get();
    *Stub_DrawShapeLastNum_148_get();
    *Stub_DrawShapeLastX_149_get();
    *Stub_DrawShapeLastY_150_get();
    *Stub_DrawShapeLastWindow_151_get();
    *Stub_DrawShapeLastFlags_152_get();
    *TemplateStubTable_179_get();
    *OverlayStubTable_180_get();
    *SmudgeStubTable_181_get();
    *HouseTypeTable_55_get();
    *HouseTable_184_get();
    *HouseInitFlag_185_get();
    *PlayerPtr_56_get();
    *DummyType_186_get();
    *Infantry_57_get();
    *Units_58_get();
    *Buildings_59_get();
    *Vessels_60_get();
    *Aircraft_61_get();
    *Logic_62_get();
    *CurrentObject_63_get();
    *AllowVoice_64_get();
    *FormMove_65_get();
    *FormSpeed_66_get();
    *FormMaxSpeed_67_get();
    *TriggerPool_189_get();
    *TriggerPoolCount_190_get();
    *SeenBuff_68_get();
    *HidPage_69_get();
    *SeenPage_70_get();
    *LogicPageStorage_193_get();
    *LogicPage_71_get();
    *GamePalette_72_get();
    *OriginalPalette_73_get();
    *ColorRemaps_74_get();
    *Theaters_75_get();
    *TheaterBufferObj_201_get();
    *TheaterBuffer_76_get();
    *FastKey_77_get();
    *LastTheater_78_get();
    *TheaterData_80_get();
    *DummyIconset_202_get();
    *DummyIconsetInit_203_get();
    *INISection_206_get();
    *INIEntry_207_get();
    *INIValue_208_get();
    *INITrig_209_get();
    *INICount_210_get();
    *UUData_213_get();
    *UULen_214_get();
    *UUSection_215_get();
    *_staging_buffer_81_get();
    *Scen_82_get();
    *Debug_Map_83_get();
    *Debug_Unshroud_84_get();
    *PassedProximity_85_get();
    *ScenarioInit_86_get();
    *ShareAllyVisibility_87_get();
    *GlyphXClientSidebarWidthInLeptons_88_get();
    *WindowList_89_get();
    *Window_90_get();
    *Session_91_get();
    *Rule_92_get();
    *Options_93_get();
    *OutList_94_get();
    *ChronalVortex_95_get();
    *KeyboardObj_218_get();
    *Keyboard_96_get();
    *Buttons_97_get();
    *Map_124_get();
    *Layer_104_get();
    *FadingBrighten_105_get();
    *FadingShade_106_get();
    *FadingWayDark_107_get();
    *FadingLight_108_get();
    *FadingGreen_109_get();
    *FadingYellow_110_get();
    *FadingRed_111_get();
    *TranslucentTable_112_get();
    *WhiteTranslucentTable_113_get();
    *MouseTranslucentTable_114_get();
    *TransIconset_115_get();
    *UnitShadow_116_get();
    *UnitShadowAir_117_get();
    *SpecialGhost_118_get();
    *ShadowShapes_120_get();
    *ShadowTrans_121_get();
    *CellRedraw_122_get();
    *TacButton_119_get();
    *IgnoreViewConstraints_123_get();
    *TEX_X_223_get();
    *TEX_Y_224_get();
    *TEX_W_225_get();
    *_priority_actions_246_get();
}

impl Default for LogicClass {
    fn default() -> Self { unsafe { std::mem::zeroed() } }
}
