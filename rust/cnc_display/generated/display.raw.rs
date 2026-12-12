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
pub type ZoneType = libc::c_char;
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
pub unsafe fn operator_inc_0(ht: *mut HousesType) -> HousesType {
    (*ht) = ((((*ht) as i32) + (1)) as HousesType);
    return (*ht);
}
pub unsafe fn operator_post_inc_1(ht: *mut HousesType, mut _a1: i32) -> HousesType {
    let mut o: HousesType = (*ht);
    (*ht) = ((((*ht) as i32) + (1)) as HousesType);
    return o;
}
pub type LayerType = libc::c_char;
pub const LayerType_LAYER_NONE: LayerType = -1;
pub const LayerType_LAYER_SURFACE: LayerType = 0;
pub const LayerType_LAYER_GROUND: LayerType = 1;
pub const LayerType_LAYER_AIR: LayerType = 2;
pub const LayerType_LAYER_TOP: LayerType = 3;
pub const LayerType_LAYER_COUNT: LayerType = 4;
pub const LayerType_LAYER_FIRST: LayerType = 0;
pub unsafe fn operator_inc_2(n: *mut LayerType) -> LayerType {
    (*n) = ((((*n) as i32) + (1)) as LayerType);
    return (*n);
}
pub unsafe fn operator_post_inc_3(n: *mut LayerType, mut _a1: i32) -> LayerType {
    let mut o: LayerType = (*n);
    (unsafe {
        let _n: *mut LayerType = n;
        operator_inc_2(_n)
    });
    return o;
}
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
pub type TheaterType = libc::c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 0;
pub const TheaterType_THEATER_SNOW: TheaterType = 1;
pub const TheaterType_THEATER_INTERIOR: TheaterType = 2;
pub const TheaterType_THEATER_COUNT: TheaterType = 3;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
pub unsafe fn operator_inc_4(n: *mut TheaterType) -> TheaterType {
    (*n) = ((((*n) as i32) + (1)) as TheaterType);
    return (*n);
}
pub unsafe fn operator_post_inc_5(n: *mut TheaterType, mut _a1: i32) -> TheaterType {
    let mut o: TheaterType = (*n);
    (unsafe {
        let _n: *mut TheaterType = n;
        operator_inc_4(_n)
    });
    return o;
}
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
pub const OverlayType_OVERLAY_FLAG_SPOT: OverlayType = 19;
pub const OverlayType_OVERLAY_WOOD_CRATE: OverlayType = 20;
pub const OverlayType_OVERLAY_STEEL_CRATE: OverlayType = 21;
pub const OverlayType_OVERLAY_FENCE: OverlayType = 22;
pub const OverlayType_OVERLAY_WATER_CRATE: OverlayType = 23;
pub const OverlayType_OVERLAY_COUNT: OverlayType = 24;
pub const OverlayType_OVERLAY_FIRST: OverlayType = 0;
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
pub type SpeedType = libc::c_char;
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
pub unsafe fn operator_inc_6(n: *mut FacingType) -> FacingType {
    (*n) = ((((*n) as i32) + (1)) as FacingType);
    return (*n);
}
pub unsafe fn operator_post_inc_7(n: *mut FacingType, mut _a1: i32) -> FacingType {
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
pub type SourceType = libc::c_char;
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
pub const UnitType_UNIT_CHRONOTANK: UnitType = 14;
pub const UnitType_UNIT_TESLATANK: UnitType = 15;
pub const UnitType_UNIT_MAD: UnitType = 16;
pub const UnitType_UNIT_DEMOTRUCK: UnitType = 17;
pub const UnitType_UNIT_COUNT: UnitType = 18;
pub static mut LEFTPRESS_8: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut LEFTHELD_9: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut LEFTRELEASE_10: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 4 });
pub static mut LEFTUP_11: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 8 });
pub static mut RIGHTPRESS_12: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 16 });
pub static mut RIGHTHELD_13: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 32 });
pub static mut RIGHTRELEASE_14: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 64 });
pub static mut RIGHTUP_15: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 128 });
pub static mut KEYBOARD_INPUT_16: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 256 });
pub static mut SHAPE_NORMAL_17: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SHAPE_WIN_REL_18: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 16 });
pub static mut SHAPE_CENTER_19: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 32 });
pub static mut SHAPE_FADING_20: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 256 });
pub static mut SHAPE_GHOST_21: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 4096 });
pub static mut VOX_DEPLOY_22: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 6 });
pub static mut WAYPT_HOME_23: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 98 });
pub static mut WAYPT_REINF_24: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 99 });
pub static mut WAYPT_SPECIAL_25: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 100 });
pub static mut WAYPT_COUNT_26: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 101 });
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
        + ((*std::cell::LazyCell::force_mut(&mut *&raw mut AdjacentCell_50))
            [((dir as i32) & (7)) as usize] as i32)) as i16);
}
static mut AdjacentCell_50: std::cell::LazyCell<[i16; 8]> = std::cell::LazyCell::new(|| unsafe {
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
});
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
pub static mut TARGET_NONE_54: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct Pipe {
    pub Buffer: [u8; 65536],
    pub Length: i32,
}
impl DefaultConstructibleUnsafe for Pipe {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Buffer).write([0_u8; 65536]);
        (&raw mut (*this).Length).write(0);
        (*this).Buffer[(0) as usize] = 0_u8;
    }
}
impl Default for Pipe {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Pipe = <Pipe>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct Straw {
    pub Buffer: [u8; 65536],
    pub Length: i32,
    pub Pos: i32,
}
impl DefaultConstructibleUnsafe for Straw {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Buffer).write([0_u8; 65536]);
        (&raw mut (*this).Length).write(0);
        (&raw mut (*this).Pos).write(0);
        (*this).Buffer[(0) as usize] = 0_u8;
    }
}
impl Default for Straw {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Straw = <Straw>::zero_init();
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
pub struct BufferPipe {
    pub Data: *mut ::libc::c_void,
    pub Size: i32,
}
impl BufferPipe {
    pub unsafe fn construct(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) {
        (&raw mut (*this).Data).write(buffer);
        (&raw mut (*this).Size).write(size);
        (*this).Length = 0;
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
pub struct BufferStraw {
    pub Data: *mut ::libc::c_void,
    pub Size: i32,
}
impl BufferStraw {
    pub unsafe fn construct(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) {
        (&raw mut (*this).Data).write(buffer);
        (&raw mut (*this).Size).write(size);
        (*this).Length = size;
        (*this).Pos = 0;
        if (!(buffer).is_null()) && ((size) > (0)) {
            {
                let mut __tmp_0 = { ((*this).Buffer.as_mut_ptr() as *mut ::libc::c_void) };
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct VectorClass_CellClass_ {
    Data: *mut CellClass,
    Count_: i32,
    Capacity_: i32,
}
impl VectorClass_CellClass_ {
    pub unsafe fn Resize(this: *mut Self, mut count: i32) {
        if !((*this).Data).is_null() {
            libcc2rs::free_unsafe(((*this).Data as *mut ::libc::c_void));
        }
        (*this).Data = ((libcc2rs::malloc_unsafe(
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
                        let __p: *mut CellClass = Box::leak(Box::new(<CellClass>::zero_init()));
                        DefaultConstructibleUnsafe::default_constructor(__p);
                        __p
                    };
                }
                i.postfix_inc();
            }
        }
    }
    pub unsafe fn operator_index_6(this: *mut Self, mut index: i32) -> *mut CellClass {
        return &mut (*(*this).Data.offset((index) as isize));
    }
    pub unsafe fn operator_index_7(this: *const Self, mut index: i32) -> *const CellClass {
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
impl DefaultConstructibleUnsafe for VectorClass_CellClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Data).write(std::ptr::null_mut());
        (&raw mut (*this).Count_).write(0);
        (&raw mut (*this).Capacity_).write(0);
    }
}
impl Default for VectorClass_CellClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: VectorClass_CellClass_ = <VectorClass_CellClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_ObjectClass_ptr_ {
    Data: *mut *mut ObjectClass,
    ActiveCount: i32,
    Capacity_: i32,
    GrowthStep: i32,
}
impl DynamicVectorClass_ObjectClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Add(this: *mut Self, object: *const *mut ObjectClass) -> i32 {
        if (((*this).ActiveCount) >= ((*this).Capacity_)) {
            let mut nc: i32 = if (((*this).Capacity_) > (0)) {
                (((*this).Capacity_) * (2))
            } else {
                (*this).GrowthStep
            };
            if ((nc) < (1)) {
                nc = 1;
            }
            let mut nd: *mut *mut ObjectClass = ((libcc2rs::malloc_unsafe(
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
            libcc2rs::free_unsafe(((*this).Data as *mut ::libc::c_void));
            (*this).Data = nd;
            (*this).Capacity_ = nc;
        }
        (*(*this).Data.offset(((*this).ActiveCount) as isize)) = (*object);
        return (*this).ActiveCount.postfix_inc();
    }
    pub unsafe fn Delete_8(this: *mut Self, object: *const *mut ObjectClass) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ActiveCount)) {
                'for_body: {
                    if ((*(*this).Data.offset((i) as isize)) == (*object)) {
                        {
                            let mut j: i32 = i;
                            'loop_: while (((j) + (1)) < ((*this).ActiveCount)) {
                                'for_body: {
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
impl DefaultConstructibleUnsafe for DynamicVectorClass_ObjectClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Data).write(std::ptr::null_mut());
        (&raw mut (*this).ActiveCount).write(0);
        (&raw mut (*this).Capacity_).write(0);
        (&raw mut (*this).GrowthStep).write(16);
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorArrayClass_ObjectClass_ptr__20__0_ {
    Collection: [DynamicVectorClass_ObjectClass_ptr_; 20],
    Active: i32,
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
    pub unsafe fn Add_7(this: *mut Self, object: *const *mut ObjectClass) -> i32 {
        return (unsafe {
            DynamicVectorClass_ObjectClass_ptr_::Add(
                &raw mut (*this).Collection[((*this).Active) as usize],
                object,
            )
        });
    }
    pub unsafe fn Delete_9(this: *mut Self, object: *const *mut ObjectClass) -> i32 {
        return (unsafe {
            DynamicVectorClass_ObjectClass_ptr_::Delete_8(
                &raw mut (*this).Collection[((*this).Active) as usize],
                object,
            )
        });
    }
}
impl DefaultConstructibleUnsafe for DynamicVectorArrayClass_ObjectClass_ptr__20__0_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Collection).write(std::array::from_fn::<_, 20, _>(|_| {
            let mut __v: DynamicVectorClass_ObjectClass_ptr_ =
                <DynamicVectorClass_ObjectClass_ptr_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (&raw mut (*this).Active).write(0);
    }
}
impl Default for DynamicVectorArrayClass_ObjectClass_ptr__20__0_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorArrayClass_ObjectClass_ptr__20__0_ =
                    <DynamicVectorArrayClass_ObjectClass_ptr__20__0_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BooleanVectorClass {
    Bits: *mut bool,
    BitCount: i32,
}
impl BooleanVectorClass {
    pub unsafe fn Resize(this: *mut Self, mut size: u32) -> i32 {
        libcc2rs::free_unsafe(((*this).Bits as *mut ::libc::c_void));
        (*this).Bits = ((libcc2rs::malloc_unsafe(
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
        libcc2rs::free_unsafe(((*this).Bits as *mut ::libc::c_void));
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
impl DefaultConstructibleUnsafe for BooleanVectorClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Bits).write(std::ptr::null_mut());
        (&raw mut (*this).BitCount).write(0);
    }
}
impl Default for BooleanVectorClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BooleanVectorClass = <BooleanVectorClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
impl DefaultConstructibleUnsafe for ObjectTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsSelectable).write(false);
        (&raw mut (*this).IsFootprint).write(false);
        (&raw mut (*this).TypeRtti).write(RTTIType_RTTI_NONE);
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TechnoTypeClass {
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
impl DefaultConstructibleUnsafe for TechnoTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).MaxSpeed).write(MPHType_MPH_IMMOBILE);
        (&raw mut (*this).Speed).write(SpeedType_SPEED_FOOT);
        (&raw mut (*this).SightRange).write(0);
        (&raw mut (*this).Adjacent).write(0);
        (&raw mut (*this).IsWall).write(false);
        (&raw mut (*this).IsBase).write(false);
        (&raw mut (*this).WidthValue).write(0);
        (&raw mut (*this).HeightValue).write(0);
        (&raw mut (*this).IsToHarvest).write(false);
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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct BuildingTypeClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct UnitTypeClass {
    pub IsToHarvest: bool,
}
impl DefaultConstructibleUnsafe for UnitTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsToHarvest).write(false);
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
pub struct InfantryTypeClass {}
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
pub struct AircraftTypeClass {}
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
pub struct VesselTypeClass {}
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
pub struct TerrainTypeClass {}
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
pub struct BulletTypeClass {}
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
pub struct AnimTypeClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TemplateTypeClass {
    pub Width: i32,
    pub Height: i32,
    pub IsCrate: bool,
}
impl DefaultConstructibleUnsafe for TemplateTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Width).write(0);
        (&raw mut (*this).Height).write(0);
        (&raw mut (*this).IsCrate).write(false);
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct OverlayTypeClass {
    pub IsCrate: bool,
    pub IsWall: bool,
}
impl DefaultConstructibleUnsafe for OverlayTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsCrate).write(false);
        (&raw mut (*this).IsWall).write(false);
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
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SmudgeTypeClass {
    pub IsBib: bool,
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
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TriggerTypeClass {
    pub Id: i32,
}
impl DefaultConstructibleUnsafe for TriggerTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Id).write(0);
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
#[cpp_from(HousesType, construct_1, value)]
pub struct HouseTypeClass {
    pub House: HousesType,
}
impl HouseTypeClass {
    pub unsafe fn construct_1(this: *mut Self, mut house: HousesType) {
        (&raw mut (*this).House).write(house);
    }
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).IsPlayerControl).write(false);
        (&raw mut (*this).IsActive).write(false);
        (&raw mut (*this).IsDefeated).write(false);
        (&raw mut (*this).IsHuman).write(false);
        (&raw mut (*this).Id).write(0);
        (&raw mut (*this).RadarSpied).write(0_u32);
        (&raw mut (*this).AllyMask).write(0_u32);
        (&raw mut (*this).BScan).write(false);
        (&raw mut (*this).IsGPSActive).write(false);
        (&raw mut (*this).UnitToTeleport).write(0);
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
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Coord).write(0_u32);
        (&raw mut (*this).IsActive).write(false);
        (&raw mut (*this).IsInLimbo).write(false);
        (&raw mut (*this).Strength).write(0);
        (&raw mut (*this).Height).write(0);
        (&raw mut (*this).Id).write(0);
        (&raw mut (*this).RttiKind).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).Layer).write(LayerType_LAYER_GROUND);
        (&raw mut (*this).TechnoFlag).write(false);
        (&raw mut (*this).FootFlag).write(false);
        (&raw mut (*this).SelectedByPlayer).write(false);
        (&raw mut (*this).OwnedByPlayer).write(false);
        (&raw mut (*this).PlayersArmy).write(false);
        (&raw mut (*this).CanRepairFlag).write(false);
        (&raw mut (*this).CanDemolishFlag).write(false);
        (&raw mut (*this).SelectResult).write(true);
        (&raw mut (*this).SelectCount).write(0);
        (&raw mut (*this).UnselectCount).write(0);
        (&raw mut (*this).LookCount).write(0);
        (&raw mut (*this).MarkCount).write(0);
        (&raw mut (*this).LastMark).write(0);
        (&raw mut (*this).RenderCount).write(0);
        (&raw mut (*this).ClickCount).write(0);
        (&raw mut (*this).LastClickAction).write(0);
        (&raw mut (*this).CenterCoordValue).write(0_u32);
        (&raw mut (*this).OwnerValue).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).TargetValue).write(0);
        (&raw mut (*this).ActionVsObject).write(ActionType_ACTION_NONE);
        (&raw mut (*this).ActionVsCell).write(ActionType_ACTION_NONE);
        (&raw mut (*this).TypePtr).write(std::ptr::null());
        (&raw mut (*this).OccupyListArr).write([0_i16; 32]);
        (&raw mut (*this).OverlapListArr).write([0_i16; 32]);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (32)) {
                'for_body: {
                    (*this).OccupyListArr[(i) as usize] = 32767_i16;
                    (*this).OverlapListArr[(i) as usize] = 32767_i16;
                }
                i.postfix_inc();
            }
        }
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
}
impl DefaultConstructibleUnsafe for TechnoClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).CloakedFlag).write(false);
        (&raw mut (*this).CloakedFlag2).write(false);
        (&raw mut (*this).DiscoveredFlag).write(false);
        (&raw mut (*this).IsDiscoveredByPlayer).write(false);
        (&raw mut (*this).CanTeleportFlag).write(false);
        (&raw mut (*this).InRangeFlag).write(false);
        (&raw mut (*this).RevealedCount).write(0);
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
pub struct FootClass {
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
impl DefaultConstructibleUnsafe for FootClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Group).write(0);
        (&raw mut (*this).XFormOffset).write(0);
        (&raw mut (*this).IsFormationMove).write(false);
        (&raw mut (*this).AdjustDestValue).write((-1_i32 as i16));
        (&raw mut (*this).HasAdjustDest).write(false);
    }
}
impl Default for FootClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FootClass = <FootClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct UnitClass {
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
impl DefaultConstructibleUnsafe for UnitClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).TypeId).write((UnitType_UNIT_NONE as i32));
        (&raw mut (*this).IsToHarvestFlag).write(false);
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
pub struct BuildingClass {}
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
pub struct VesselClass {}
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
pub struct TerrainClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AnimClass {}
impl AnimClass {
    pub unsafe fn construct_1(this: *mut Self, mut type_: i32, mut coord: u32) {
        (*this).Coord = coord;
    }
}
impl DefaultConstructibleUnsafe for AnimClass {
    unsafe fn default_constructor(this: *mut Self) {}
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TypedPtrList_InfantryClass_ {
    pub Items: [*mut InfantryClass; 64],
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TypedPtrList_InfantryClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TypedPtrList_InfantryClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TypedPtrList_InfantryClass_ =
                    <TypedPtrList_InfantryClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TypedPtrList_UnitClass_ {
    pub Items: [*mut UnitClass; 64],
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TypedPtrList_UnitClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TypedPtrList_UnitClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TypedPtrList_UnitClass_ = <TypedPtrList_UnitClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TypedPtrList_BuildingClass_ {
    pub Items: [*mut BuildingClass; 64],
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TypedPtrList_BuildingClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TypedPtrList_BuildingClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TypedPtrList_BuildingClass_ =
                    <TypedPtrList_BuildingClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TypedPtrList_VesselClass_ {
    pub Items: [*mut VesselClass; 64],
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TypedPtrList_VesselClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TypedPtrList_VesselClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TypedPtrList_VesselClass_ = <TypedPtrList_VesselClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TypedPtrList_AircraftClass_ {
    pub Items: [*mut AircraftClass; 64],
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TypedPtrList_AircraftClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TypedPtrList_AircraftClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TypedPtrList_AircraftClass_ =
                    <TypedPtrList_AircraftClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
                            'loop_: while (((j) + (1)) < ((*this).ActiveCount)) {
                                'for_body: {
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
}
impl DefaultConstructibleUnsafe for LayerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).ActiveCount).write(0);
        (&raw mut (*this).OneTimeCount).write(0);
        (&raw mut (*this).InitCount).write(0);
        (&raw mut (*this).SubmitCount).write(0);
        (&raw mut (*this).SortedAddCount).write(0);
    }
}
impl Default for LayerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: LayerClass = <LayerClass>::zero_init();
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
pub struct LogicClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TriggerClass {
    pub Id: i32,
    pub AttachCount: i32,
    pub Cell: i16,
    pub Class: *mut TriggerTypeClass,
}
impl DefaultConstructibleUnsafe for TriggerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Id).write(0);
        (&raw mut (*this).AttachCount).write(0);
        (&raw mut (*this).Cell).write((-1_i32 as i16));
        (&raw mut (*this).Class).write(std::ptr::null_mut());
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
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_into(*mut TriggerClass , to_pmutTriggerClass)]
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
impl DefaultConstructibleUnsafe for TriggerPtr {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Ptr).write(std::ptr::null_mut());
    }
}
impl Default for TriggerPtr {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerPtr = <TriggerPtr>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
}
impl DefaultConstructibleUnsafe for CellClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ID).write(0_i16);
        (&raw mut (*this).IsPlot).write(false);
        (&raw mut (*this).IsCursorHere).write(false);
        (&raw mut (*this).IsMapped).write(false);
        (&raw mut (*this).IsVisible).write(false);
        (&raw mut (*this).IsWaypoint).write(false);
        (&raw mut (*this).IsRadarCursor).write(false);
        (&raw mut (*this).IsFlagged).write(false);
        (&raw mut (*this).IsToShroud).write(false);
        (&raw mut (*this).Zones).write([0_u8; 4]);
        (&raw mut (*this).Jammed).write(0_u16);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Trigger);
        (&raw mut (*this).TType).write(TemplateType_TEMPLATE_CLEAR1);
        (&raw mut (*this).TIcon).write(0_u8);
        (&raw mut (*this).Overlay).write(OverlayType_OVERLAY_NONE);
        (&raw mut (*this).OverlayData).write(0_u8);
        (&raw mut (*this).Smudge).write(SmudgeType_SMUDGE_NONE);
        (&raw mut (*this).SmudgeData).write(0_u8);
        (&raw mut (*this).Owner).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).InfType).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).MappedMask).write(0_u32);
        (&raw mut (*this).VisibleMask).write(0_u32);
        (&raw mut (*this).Land).write(LandType_LAND_CLEAR);
        (&raw mut (*this).OverrideLand).write(LandType_LAND_CLEAR);
        (&raw mut (*this).ClearToMoveResult).write(true);
        (&raw mut (*this).JammingFlag).write(false);
        (&raw mut (*this).SpotFree).write([false; 5]);
        (&raw mut (*this).ClosestFreeValue).write(0_u32);
        (&raw mut (*this).HasClosestFree).write(false);
        (&raw mut (*this).TechnoPtr).write(std::ptr::null_mut());
        (&raw mut (*this).BuildingPtr).write(std::ptr::null_mut());
        (&raw mut (*this).ObjectPtr).write(std::ptr::null_mut());
        (&raw mut (*this).RedrawCount).write(0);
        (&raw mut (*this).LastRedrawArg).write(0);
        (&raw mut (*this).DrawCount).write(0);
        (&raw mut (*this).LastDrawX).write(0);
        (&raw mut (*this).LastDrawY).write(0);
        (&raw mut (*this).LastDrawFlag).write(0);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (MZoneType_MZONE_COUNT as i32)) {
                'for_body: {
                    (*this).Zones[(i) as usize] = 0_u8;
                }
                i.postfix_inc();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (5)) {
                'for_body: {
                    (*this).SpotFree[(i) as usize] = true;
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
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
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
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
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
impl DefaultConstructibleUnsafe for GadgetClass {
    unsafe fn default_constructor(this: *mut Self) {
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
}
impl DefaultConstructibleUnsafe for GraphicBufferClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).W).write(320);
        (&raw mut (*this).H).write(200);
        (&raw mut (*this).DirectDraw).write(false);
        (&raw mut (*this).LockCount).write(0);
        (&raw mut (*this).UnlockCount).write(0);
        (&raw mut (*this).BlitCount).write(0);
        (&raw mut (*this).LastBlit).write([0_i32; 6]);
        (&raw mut (*this).DrawRectCount).write(0);
        (&raw mut (*this).FillRectCount).write(0);
        (&raw mut (*this).LastRect).write([0_i32; 5]);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (6)) {
                'for_body: {
                    (*this).LastBlit[(i) as usize] = 0;
                }
                i.postfix_inc();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (5)) {
                'for_body: {
                    (*this).LastRect[(i) as usize] = 0;
                }
                i.postfix_inc();
            }
        }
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
impl DefaultConstructibleUnsafe for PaletteClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Data).write([0_u8; 256]);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (256)) {
                'for_body: {
                    (*this).Data[(i) as usize] = (i as u8);
                }
                i.postfix_inc();
            }
        }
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct RemapControlType {
    pub RemapTable: [u8; 256],
}
impl DefaultConstructibleUnsafe for RemapControlType {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).RemapTable).write([0_u8; 256]);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (256)) {
                'for_body: {
                    (*this).RemapTable[(i) as usize] = (i as u8);
                }
                i.postfix_inc();
            }
        }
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
pub struct TLucentType {
    pub Source: i32,
    pub Dest: i32,
    pub Translucency: i32,
    pub Padding: i32,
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
pub struct TheaterDataType {
    pub Name: [libc::c_char; 16],
    pub Root: [libc::c_char; 10],
    pub Suffix: [libc::c_char; 4],
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct Buffer {
    pub Data: [u8; 64],
}
impl DefaultConstructibleUnsafe for Buffer {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Data).write([0_u8; 64]);
        (*this).Data[(0) as usize] = 0_u8;
    }
}
impl Default for Buffer {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Buffer = <Buffer>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MFCD {
    pub Name: [libc::c_char; 64],
    pub CacheCount: i32,
    pub CacheResult: i32,
}
impl MFCD {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut name: *const libc::c_char,
        mut key: *mut ::libc::c_void,
    ) {
        (&raw mut (*this).Name).write([(0 as libc::c_char); 64]);
        (&raw mut (*this).CacheCount).write(0);
        (&raw mut (*this).CacheResult).write(1);
        (*this).Name[(0) as usize] = (0 as libc::c_char);
        (unsafe {
            let _dst: *mut libc::c_char = (*this).Name.as_mut_ptr();
            let _cap: i32 = (::std::mem::size_of::<[libc::c_char; 64]>() as i32);
            Copy_Name_79(_dst, name, _cap)
        });
    }
}
impl DefaultConstructibleUnsafe for MFCD {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Name).write([(0 as libc::c_char); 64]);
        (&raw mut (*this).CacheCount).write(0);
        (&raw mut (*this).CacheResult).write(1);
        (*this).Name[(0) as usize] = (0 as libc::c_char);
    }
}
impl Default for MFCD {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MFCD = <MFCD>::zero_init();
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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
#[cpp_from(*const libc::c_char , construct, value)]
pub struct RawFileClass {
    pub Name: [libc::c_char; 64],
    pub Available: bool,
}
impl RawFileClass {
    pub unsafe fn construct(this: *mut Self, mut name: *const libc::c_char) {
        (&raw mut (*this).Name).write([(0 as libc::c_char); 64]);
        (&raw mut (*this).Available).write(false);
        (*this).Name[(0) as usize] = (0 as libc::c_char);
        (unsafe {
            let _dst: *mut libc::c_char = (*this).Name.as_mut_ptr();
            let _cap: i32 = (::std::mem::size_of::<[libc::c_char; 64]>() as i32);
            Copy_Name_79(_dst, name, _cap)
        });
    }
    pub unsafe fn Is_Available(this: *const Self) -> bool {
        return (*this).Available;
    }
}
impl Default for RawFileClass {
    fn default() -> Self {
        unsafe { <RawFileClass>::zero_init() }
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
pub struct CCINIClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ScenarioClass {
    pub Theater: TheaterType,
    pub Waypoint: [i16; 128],
    pub Views: [i16; 4],
}
impl DefaultConstructibleUnsafe for ScenarioClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Theater).write(TheaterType_THEATER_NONE);
        (&raw mut (*this).Waypoint).write([0_i16; 128]);
        (&raw mut (*this).Views).write([0_i16; 4]);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (128)) {
                'for_body: {
                    (*this).Waypoint[(i) as usize] = (-1_i32 as i16);
                }
                i.postfix_inc();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (4)) {
                'for_body: {
                    (*this).Views[(i) as usize] = (-1_i32 as i16);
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
pub struct NodePlayerRec {
    pub ID: HousesType,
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
pub struct NodeNameType {
    pub Player: NodePlayerRec,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
impl DefaultConstructibleUnsafe for PlayerList {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 16]);
        (&raw mut (*this).Storage).write([<NodeNameType>::default(); 16]);
        (&raw mut (*this).ActiveCount).write(0);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (16)) {
                'for_body: {
                    (*this).Items[(i) as usize] =
                        (&mut (*this).Storage[(i) as usize] as *mut NodeNameType);
                    (*this).Storage[(i) as usize].Player.ID = HousesType_HOUSE_NONE;
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for PlayerList {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PlayerList = <PlayerList>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MessageListClass {
    pub NumMessagesValue: i32,
}
impl MessageListClass {
    pub unsafe fn Num_Messages(this: *const Self) -> i32 {
        return (*this).NumMessagesValue;
    }
}
impl DefaultConstructibleUnsafe for MessageListClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).NumMessagesValue).write(0);
    }
}
impl Default for MessageListClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MessageListClass = <MessageListClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SessionClass {
    pub Type: GameType,
    pub Players: PlayerList,
    pub Messages: MessageListClass,
}
impl DefaultConstructibleUnsafe for SessionClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(GameType_GAME_NORMAL);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Players);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Messages);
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
pub struct RulesClass {
    pub IsAllyReveal: bool,
}
impl DefaultConstructibleUnsafe for RulesClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsAllyReveal).write(false);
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
pub struct OptionsClass {
    pub FixupCount: i32,
}
impl OptionsClass {
    pub unsafe fn Fixup_Palette(this: *mut Self) {
        (*this).FixupCount.postfix_inc();
    }
}
impl DefaultConstructibleUnsafe for OptionsClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).FixupCount).write(0);
    }
}
impl Default for OptionsClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OptionsClass = <OptionsClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
impl DefaultConstructibleUnsafe for EventClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write((EventClass_EventType_OTHER as i32));
        (&raw mut (*this).Param1).write(0);
        (&raw mut (*this).Param2).write(0);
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
impl DefaultConstructibleUnsafe for EventListClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).AddCount).write(0);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Last);
    }
}
impl Default for EventListClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: EventListClass = <EventListClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
impl DefaultConstructibleUnsafe for ChronalVortexClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).SetRedrawCount).write(0);
        (&raw mut (*this).RenderCount).write(0);
    }
}
impl Default for ChronalVortexClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ChronalVortexClass = <ChronalVortexClass>::zero_init();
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
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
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
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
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
    pub unsafe fn ID_30(this: *mut Self, ptr: *const CellClass) -> i32 {
        return (unsafe { VectorClass_CellClass_::ID_9(&raw const (*this).Array, ptr) });
    }
}
impl DefaultConstructibleUnsafe for MapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).MapCellX).write(0);
        (&raw mut (*this).MapCellY).write(0);
        (&raw mut (*this).MapCellWidth).write(0);
        (&raw mut (*this).MapCellHeight).write(0);
        (&raw mut (*this).TotalValue).write(0);
        (&raw mut (*this).IsSmall).write(false);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Array);
        (&raw mut (*this).XSize).write(0);
        (&raw mut (*this).YSize).write(0);
        (&raw mut (*this).Size).write(0);
        (&raw mut (*this).GIsToRedraw).write(false);
        (&raw mut (*this).GIsToUpdate).write(false);
        (&raw mut (*this).OneTimeCount).write(0);
        (&raw mut (*this).InitClearCount).write(0);
        (&raw mut (*this).InitIOCount).write(0);
        (&raw mut (*this).InitTheaterCount).write(0);
        (&raw mut (*this).LastTheaterArg).write(0);
        (&raw mut (*this).AICount).write(0);
        (&raw mut (*this).DrawItCount).write(0);
        (&raw mut (*this).FlagRedrawCount).write(0);
        (&raw mut (*this).FlagRedrawLast).write(0);
        (&raw mut (*this).AddButtonCount).write(0);
        (&raw mut (*this).SetDefaultMouseCount).write(0);
        (&raw mut (*this).LastMouseShape).write(0);
        (&raw mut (*this).LastMouseSmall).write(0);
        (&raw mut (*this).RevertMouseCount).write(0);
        (&raw mut (*this).InitCount).write(0);
        (&raw mut (*this).LastInitTheater).write(0);
        (&raw mut (*this).CloseObjectCount).write(0);
        (&raw mut (*this).CloseObjectValue).write(std::ptr::null_mut());
        (&raw mut (*this).ReadBinaryCount).write(0);
        (&raw mut (*this).WriteBinaryCount).write(0);
        (&raw mut (*this).WriteBinaryValue).write(0);
        (&raw mut (*this).SetMapDimsCount).write(0);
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
struct DisplayClass_TacticalClass {}
impl DefaultConstructibleUnsafe for DisplayClass_TacticalClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for DisplayClass_TacticalClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DisplayClass_TacticalClass = <DisplayClass_TacticalClass>::zero_init();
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
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct DisplayClass {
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
    IsRubberBand: u32,
    IsTentative: u32,
    IsShadowPresent: u32,
    BandX: i32,
    BandY: i32,
    NewX: i32,
    NewY: i32,
    SaveLoadPadding: [u8; 1024],
}
impl DisplayClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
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
        (&raw mut (*this).PendingHouse).write((0 as libc::c_char));
        (&raw mut (*this).TacPixelX).write(0_i32);
        (&raw mut (*this).TacPixelY).write(0_i32);
        (&raw mut (*this).DesiredTacticalCoord).write(0_u32);
        (&raw mut (*this).IsToRedraw).write(0_u32);
        (&raw mut (*this).IsRepairMode).write(0_u32);
        (&raw mut (*this).IsSellMode).write(0_u32);
        (&raw mut (*this).IsTargettingMode).write((0 as libc::c_char));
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
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CellRedraw_122)),
                (cell as i32),
            )
        });
    }
}
impl Default for DisplayClass {
    fn default() -> Self {
        unsafe {
            DisplayClass {
                TacticalCoord: 0_u32,
                TacLeptonWidth: 0_u16,
                TacLeptonHeight: 0_u16,
                ZoneCell: 0_i16,
                ZoneOffset: 0_i16,
                CursorSize: std::ptr::null(),
                CursorShapeSave: [0_i16; 256],
                ProximityCheck: false,
                PendingObjectPtr: std::ptr::null_mut(),
                PendingObject: std::ptr::null(),
                PendingHouse: (0 as libc::c_char),
                TacPixelX: 0_i32,
                TacPixelY: 0_i32,
                DesiredTacticalCoord: 0_u32,
                IsToRedraw: 0_u32,
                IsRepairMode: 0_u32,
                IsSellMode: 0_u32,
                IsTargettingMode: (0 as libc::c_char),
                IsRubberBand: 0_u32,
                IsTentative: 0_u32,
                IsShadowPresent: 0_u32,
                BandX: 0_i32,
                BandY: 0_i32,
                NewX: 0_i32,
                NewY: 0_i32,
                SaveLoadPadding: [0_u8; 1024],
            }
        }
    }
}
pub unsafe fn Copy_Name_79(mut dst: *mut libc::c_char, mut src: *const libc::c_char, mut cap: i32) {
    let mut i: i32 = 0;
    if !(src).is_null() {
        'loop_: while ((*src.offset((i) as isize)) != 0) && ((i) < ((cap) - (1))) {
            (*dst.offset((i) as isize)) = (*src.offset((i) as isize));
            i.postfix_inc();
        }
    }
    (*dst.offset((i) as isize)) = (0 as libc::c_char);
}
pub static mut Stub_MouseX_98: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_MouseY_99: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_ShiftDown_100: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_TargetLegalFlag_101: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_AsObjectPtr_102: std::cell::LazyCell<*mut ObjectClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut Stub_TypeInitCount_103: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_TypeInitLast_125: std::cell::LazyCell<[i32; 16]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 16] });
pub static mut Stub_HideMouseCount_126: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_ShowMouseCount_127: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_SpeakCount_128: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_SpeakLast_129: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_GlyphXCount_130: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_GlyphXChecksum_131: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_ChangeWindowCount_132: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_ChangeWindowLast_133: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_ResetTheaterCount_134: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_PaletteBuildCount_135: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_RetrieveCount_136: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_LastRetrieveName_137: std::cell::LazyCell<[libc::c_char; 64]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 64] });
pub static mut Stub_LoadAllocCount_138: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_FindOrMakeCount_139: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_UnselectAllCount_140: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_BenchCounts_141: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut Stub_RandomIndex_142: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_RandomValues_143: std::cell::LazyCell<[i32; 1024]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 1024] });
pub static mut Stub_RandomValueCount_144: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_StringWidthPerChar_145: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 8 });
pub static mut Stub_StringWidthOverride_146: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 });
pub static mut Stub_DrawShapeCount_147: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_DrawShapeLastNum_148: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_DrawShapeLastX_149: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_DrawShapeLastY_150: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_DrawShapeLastWindow_151: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_DrawShapeLastFlags_152: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn Random_Pick_153(mut low: i32, mut high: i32) -> i32 {
    let mut value: i32 = low;
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_RandomIndex_142))
        < (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_RandomValueCount_144)))
    {
        value = (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_RandomValues_143))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_RandomIndex_142)).postfix_inc())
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_RandomValueCount_144)) =
        if ((count) > (1024)) { 1024 } else { count };
    {
        let mut i: i32 = 0;
        'loop_: while ((i)
            < (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_RandomValueCount_144)))
        {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_RandomValues_143))
                    [(i) as usize] = (*values.offset((i) as isize));
            }
            i.postfix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_RandomIndex_142)) = 0;
}
pub unsafe fn Stub_Random_Queue_Count_155() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_RandomValueCount_144));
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
pub unsafe fn Move_Point_158(x: *mut i16, y: *mut i16, mut dir: DirType, mut distance: u16) {
    (*x) = ((((*x) as i32)
        + ((((((*std::cell::LazyCell::force_mut(&mut *&raw mut CosTable_159))[(dir as u8) as usize]
            as i8) as i32)
            * (distance as i32))
            * (2))
            / (256))) as i16);
    (*y) = ((((*y) as i32)
        - ((((((*std::cell::LazyCell::force_mut(&mut *&raw mut SinTable_160))[(dir as u8) as usize]
            as i8) as i32)
            * (distance as i32))
            * (2))
            / (256))) as i16);
}
static mut CosTable_159: std::cell::LazyCell<[u8; 256]> = std::cell::LazyCell::new(|| unsafe {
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
});
static mut SinTable_160: std::cell::LazyCell<[u8; 256]> = std::cell::LazyCell::new(|| unsafe {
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
});
pub unsafe fn Coord_Move_161(mut start: u32, mut dir: DirType, mut distance: u16) -> u32 {
    let mut x: i16 = ((unsafe { Coord_X_31(start) }) as i16);
    let mut y: i16 = ((unsafe { Coord_Y_32(start) }) as i16);
    (unsafe { Move_Point_158(&mut x, &mut y, dir, distance) });
    return (unsafe { XY_Coord_30((x as u16), (y as u16)) });
}
pub unsafe fn String_Pixel_Width_162(mut text: *const libc::c_char) -> i32 {
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_StringWidthOverride_146)) >= (0)) {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_StringWidthOverride_146));
    }
    if !(!(text).is_null()) {
        return 0;
    }
    let mut len: i32 = 0;
    'loop_: while ((*text.offset((len) as isize)) != 0) {
        len.postfix_inc();
    }
    return ((len) * (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_StringWidthPerChar_145)));
}
pub unsafe fn Get_Mouse_X_163() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MouseX_98));
}
pub unsafe fn Get_Mouse_Y_164() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MouseY_99));
}
pub unsafe fn Hide_Mouse_165() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_HideMouseCount_126)).postfix_inc();
}
pub unsafe fn Show_Mouse_166() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ShowMouseCount_127)).postfix_inc();
}
pub unsafe fn BStart_167(mut bench: BenchType) {
    if ((bench as i32) >= (0)) && ((bench as i32) < (BenchType_BENCH_COUNT as i32)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_BenchCounts_141))
            [(bench as i32) as usize]
            .postfix_inc();
    }
}
pub unsafe fn BEnd_168(mut bench: BenchType) {
    if ((bench as i32) >= (0)) && ((bench as i32) < (BenchType_BENCH_COUNT as i32)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_BenchCounts_141))
            [(bench as i32) as usize]
            .postfix_inc();
    }
}
pub unsafe fn Speak_169(mut voc: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SpeakCount_128)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SpeakLast_129)) = (voc as i32);
}
pub unsafe fn GlyphX_Debug_Print_170(mut text: *const libc::c_char) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_GlyphXCount_130)).postfix_inc();
    if !(text).is_null() {
        {
            let mut p: *const libc::c_char = text;
            'loop_: while ((*p) != 0) {
                'for_body: {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_GlyphXChecksum_131)) =
                        (((*std::cell::LazyCell::force_mut(
                            &mut *&raw mut Stub_GlyphXChecksum_131,
                        )) * (31))
                            + (((*p) as u8) as i32));
                }
                p.postfix_inc();
            }
        }
    }
}
pub unsafe fn DLL_Export_Get_Input_Key_State_171(mut key: KeyNumType) -> bool {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ShiftDown_100)) != (0));
}
pub unsafe fn As_Target_172(mut cell: i16) -> i32 {
    return (((1073741824_i64) + (((cell as u16) as i32) as i64)) as i32);
}
pub unsafe fn Target_Legal_173(mut target: i32) -> bool {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_TargetLegalFlag_101)) != (0))
        && ((target) != (0));
}
pub unsafe fn TargetClass_174(mut object: *const ObjectClass) -> i32 {
    return if !(object).is_null() {
        (unsafe { ObjectClass::As_Target(&raw const (*object)) })
    } else {
        0
    };
}
pub unsafe fn CC_Draw_Shape_175(
    mut shapes: *const ::libc::c_void,
    mut shapenum: i32,
    mut x: i32,
    mut y: i32,
    mut window: WindowNumberType,
    mut flags: i32,
    mut fading: *const ::libc::c_void,
    mut ghost: *const ::libc::c_void,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DrawShapeCount_147)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DrawShapeLastNum_148)) = shapenum;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DrawShapeLastX_149)) = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DrawShapeLastY_150)) = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DrawShapeLastWindow_151)) =
        (window as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DrawShapeLastFlags_152)) = flags;
}
pub unsafe fn Target_Legal_Object_176(mut object: *const ObjectClass) -> bool {
    return (!(object).is_null())
        && (unsafe {
            Target_Legal_173((unsafe { ObjectClass::As_Target(&raw const (*object)) }))
        });
}
pub unsafe fn As_Object_177(mut target: i32) -> *mut ObjectClass {
    if ((target) == (0)) {
        return std::ptr::null_mut();
    }
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_AsObjectPtr_102));
}
impl Pipe {
    pub unsafe fn Put(this: *mut Self, mut source: *const ::libc::c_void, mut size: i32) -> i32 {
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
                        as *mut ::libc::c_void)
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
    pub unsafe fn Get(this: *mut Self, mut dest: *mut ::libc::c_void, mut size: i32) -> i32 {
        let mut avail: i32 = (((*this).Length) - ((*this).Pos));
        let mut n: i32 = if ((size) < (avail)) { size } else { avail };
        if ((n) < (0)) {
            n = 0;
        }
        if ((n) > (0)) && (!(dest).is_null()) {
            {
                let mut __tmp_5 = {
                    ((*this).Buffer.as_mut_ptr().offset(((*this).Pos) as isize)
                        as *const ::libc::c_void)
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
impl BufferPipe {}
impl BufferStraw {}
pub unsafe fn Note_Type_Init_178(mut index: i32, mut theater: TheaterType) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_TypeInitCount_103)).postfix_inc();
    if ((index) >= (0)) && ((index) < (16)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_TypeInitLast_125))[(index) as usize] =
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
}
impl OverlayTypeClass {
    pub unsafe fn Init(mut theater: TheaterType) {
        (unsafe { Note_Type_Init_178(9, theater) });
    }
}
impl SmudgeTypeClass {
    pub unsafe fn Init(mut theater: TheaterType) {
        (unsafe { Note_Type_Init_178(10, theater) });
    }
}
pub static mut TemplateStubTable_179: std::cell::LazyCell<[TemplateTypeClass; 512]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 512, _>(|_| {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut OverlayStubTable_180: std::cell::LazyCell<[OverlayTypeClass; 64]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut SmudgeStubTable_181: std::cell::LazyCell<[SmudgeTypeClass; 64]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
impl TemplateTypeClass {
    pub unsafe fn As_Reference(mut type_: TemplateType) -> *const TemplateTypeClass {
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut TemplateStubTable_179))
            [((type_ as u32) & (511_u32)) as usize];
    }
}
impl OverlayTypeClass {
    pub unsafe fn As_Reference(mut type_: OverlayType) -> *const OverlayTypeClass {
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayStubTable_180))
            [(((type_ as i32) + (1)) & (63)) as usize];
    }
}
impl SmudgeTypeClass {
    pub unsafe fn As_Reference(mut type_: SmudgeType) -> *const SmudgeTypeClass {
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeStubTable_181))
            [(((type_ as i32) + (1)) & (63)) as usize];
    }
}
pub unsafe fn Stub_Set_Smudge_Bib_182(mut type_: i32, mut bib: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeStubTable_181))
        [(((type_) + (1)) & (63)) as usize]
        .IsBib = ((bib) != (0));
}
pub unsafe fn Stub_Set_Overlay_Wall_183(mut type_: i32, mut wall: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayStubTable_180))
        [(((type_) + (1)) & (63)) as usize]
        .IsWall = ((wall) != (0));
}
pub static mut HouseTypeTable_55: std::cell::LazyCell<[HouseTypeClass; 32]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 32, _>(|_| {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut HouseTable_184: std::cell::LazyCell<[HouseClass; 32]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 32, _>(|_| {
            let mut __v: HouseClass = <HouseClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut HouseInitFlag_185: std::cell::LazyCell<[bool; 32]> =
    std::cell::LazyCell::new(|| unsafe { [false; 32] });
impl HouseClass {
    pub unsafe fn Stub_Set_House(this: *mut Self, mut house: HousesType) {
        let mut idx: i32 = ((house as i32) + (1));
        if ((idx) < (0)) || ((idx) >= (32)) {
            idx = 0;
        }
        (*this).Class = (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypeTable_55))
            [(idx) as usize] as *mut HouseTypeClass);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypeTable_55))[(idx) as usize].House =
            house;
        (*this).Id = idx;
    }
}
impl HouseClass {
    pub unsafe fn Stub_Make_House(mut house: HousesType) -> *mut HouseClass {
        let mut idx: i32 = ((house as i32) + (1));
        if ((idx) < (0)) || ((idx) >= (32)) {
            return std::ptr::null_mut();
        }
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseInitFlag_185))[(idx) as usize]) {
            (unsafe {
                HouseClass::Stub_Set_House(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_184))
                        [(idx) as usize],
                    house,
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseInitFlag_185))[(idx) as usize] =
                true;
        }
        return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_184))
            [(idx) as usize] as *mut HouseClass);
    }
}
impl HouseClass {
    pub unsafe fn As_Pointer(mut house: HousesType) -> *mut HouseClass {
        if ((house as i32) < (0)) || ((house as i32) >= (HousesType_HOUSE_COUNT as i32)) {
            return std::ptr::null_mut();
        }
        return (unsafe { HouseClass::Stub_Make_House(house) });
    }
}
impl HouseClass {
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
}
impl HouseClass {
    pub unsafe fn Is_Ally_6(this: *const Self, mut house: HousesType) -> bool {
        let mut idx: i32 = ((house as i32) + (1));
        if ((idx) < (0)) || ((idx) >= (32)) {
            return false;
        }
        return (((((*this).AllyMask) >> (idx)) & (1_u32)) != (0_u32));
    }
}
pub static mut PlayerPtr_56: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut DummyType_186: std::cell::LazyCell<ObjectTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: ObjectTypeClass = <ObjectTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
impl ObjectClass {
    pub unsafe fn Class_Of(this: *const Self) -> *const ObjectTypeClass {
        return if !((*this).TypePtr).is_null() {
            (&(*(*this).TypePtr) as *const ObjectTypeClass)
        } else {
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut DummyType_186))
                as *const ObjectTypeClass)
        };
    }
}
impl ObjectClass {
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
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_63)),
                &mut _object,
            )
        });
        return true;
    }
}
impl ObjectClass {
    pub unsafe fn Unselect(this: *mut Self) {
        (*this).UnselectCount.postfix_inc();
        (*this).SelectedByPlayer = false;
        (unsafe {
            let mut _object: *mut ObjectClass = this;
            DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Delete_9(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_63)),
                &mut _object,
            )
        });
    }
}
impl ObjectClass {
    pub unsafe fn Look(this: *mut Self) {
        (*this).LookCount.postfix_inc();
    }
}
impl ObjectClass {
    pub unsafe fn Mark(this: *mut Self, mut mark: MarkType) -> bool {
        (*this).MarkCount.postfix_inc();
        (*this).LastMark = (mark as i32);
        return true;
    }
}
impl ObjectClass {
    pub unsafe fn Render(this: *mut Self, mut forced: bool) {
        (*this).RenderCount.postfix_inc();
    }
}
impl ObjectClass {
    pub unsafe fn Active_Click_With_22(
        this: *mut Self,
        mut action: ActionType,
        mut object: *const ObjectClass,
    ) {
        (*this).ClickCount.postfix_inc();
        (*this).LastClickAction = (action as i32);
    }
}
impl ObjectClass {
    pub unsafe fn Active_Click_With_23(this: *mut Self, mut action: ActionType, mut cell: i16) {
        (*this).ClickCount.postfix_inc();
        (*this).LastClickAction = (action as i32);
    }
}
impl ObjectClass {
    pub unsafe fn What_Action_24(this: *const Self, mut object: *const ObjectClass) -> ActionType {
        return (*this).ActionVsObject;
    }
}
impl ObjectClass {
    pub unsafe fn What_Action_25(this: *const Self, mut cell: i16) -> ActionType {
        return (*this).ActionVsCell;
    }
}
impl TechnoClass {
    pub unsafe fn Is_Cloaked_2(this: *const Self, mut house: *mut HouseClass) -> bool {
        return ((*this).CloakedFlag) || ((*this).CloakedFlag2);
    }
}
impl TechnoClass {
    pub unsafe fn Is_Cloaked_3(
        this: *const Self,
        mut house: *mut HouseClass,
        mut always: bool,
    ) -> bool {
        return ((*this).CloakedFlag) || ((*this).CloakedFlag2);
    }
}
impl TechnoClass {
    pub unsafe fn Is_Discovered_By_Player(this: *const Self, mut house: *mut HouseClass) -> bool {
        return (*this).DiscoveredFlag;
    }
}
impl TechnoClass {
    pub unsafe fn Revealed(this: *mut Self, mut house: *mut HouseClass) {
        (*this).RevealedCount.postfix_inc();
    }
}
impl TechnoClass {
    pub unsafe fn Can_Teleport_Here(this: *const Self, mut cell: i16) -> bool {
        return (*this).CanTeleportFlag;
    }
}
impl TechnoClass {
    pub unsafe fn In_Range(this: *const Self, mut target: i32, mut distance: i32) -> bool {
        return (*this).InRangeFlag;
    }
}
impl AnimClass {}
pub static mut Infantry_57: std::cell::LazyCell<TypedPtrList_InfantryClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TypedPtrList_InfantryClass_ = <TypedPtrList_InfantryClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Units_58: std::cell::LazyCell<TypedPtrList_UnitClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TypedPtrList_UnitClass_ = <TypedPtrList_UnitClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Buildings_59: std::cell::LazyCell<TypedPtrList_BuildingClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TypedPtrList_BuildingClass_ = <TypedPtrList_BuildingClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Vessels_60: std::cell::LazyCell<TypedPtrList_VesselClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TypedPtrList_VesselClass_ = <TypedPtrList_VesselClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Aircraft_61: std::cell::LazyCell<TypedPtrList_AircraftClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TypedPtrList_AircraftClass_ = <TypedPtrList_AircraftClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Logic_62: std::cell::LazyCell<LogicClass> =
    std::cell::LazyCell::new(|| unsafe { <LogicClass>::default() });
pub static mut CurrentObject_63: std::cell::LazyCell<
    DynamicVectorArrayClass_ObjectClass_ptr__20__0_,
> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: DynamicVectorArrayClass_ObjectClass_ptr__20__0_ =
            <DynamicVectorArrayClass_ObjectClass_ptr__20__0_>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut AllowVoice_64: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut FormMove_65: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut FormSpeed_66: std::cell::LazyCell<SpeedType> =
    std::cell::LazyCell::new(|| unsafe { SpeedType_SPEED_WHEEL });
pub static mut FormMaxSpeed_67: std::cell::LazyCell<MPHType> =
    std::cell::LazyCell::new(|| unsafe { MPHType_MPH_LIGHT_SPEED });
pub unsafe fn Unselect_All_187() -> bool {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_UnselectAllCount_140)).postfix_inc();
    'loop_: while ((unsafe {
        DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_63)),
        )
    }) > (0))
    {
        let mut obj: *mut ObjectClass = (*(unsafe {
            DynamicVectorArrayClass_ObjectClass_ptr__20__0_::operator_index_5(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_63)),
                0_u32,
            )
        }));
        let mut before: i32 = (unsafe {
            DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_63)),
            )
        });
        (unsafe { ObjectClass::Unselect(&raw mut (*obj)) });
        if ((unsafe {
            DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_63)),
            )
        }) >= (before))
        {
            break;
        }
    }
    return true;
}
pub unsafe fn Unselect_All_Except_188(mut except: *mut ObjectClass) -> bool {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_UnselectAllCount_140)).postfix_inc();
    {
        let mut i: i32 = ((unsafe {
            DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_63)),
            )
        }) - (1));
        'loop_: while ((i) >= (0)) {
            'for_body: {
                let mut obj: *mut ObjectClass = (*(unsafe {
                    DynamicVectorArrayClass_ObjectClass_ptr__20__0_::operator_index_5(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_63)),
                        (i as u32),
                    )
                }));
                if ((obj) != (except)) {
                    (unsafe { ObjectClass::Unselect(&raw mut (*obj)) });
                }
            }
            i.postfix_dec();
        }
    }
    return true;
}
impl LayerClass {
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
}
impl LayerClass {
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
}
impl LayerClass {
    pub unsafe fn Sort(this: *mut Self) {
        {
            let mut i: i32 = 1;
            'loop_: while ((i) < ((*this).ActiveCount)) {
                'for_body: {
                    let mut key: *mut ObjectClass = (*this).Items[(i) as usize];
                    let mut j: i32 = ((i) - (1));
                    'loop_: while ((j) >= (0)) {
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
pub static mut TriggerPool_189: std::cell::LazyCell<[TriggerClass; 64]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: TriggerClass = <TriggerClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut TriggerPoolCount_190: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn Find_Or_Make_191(mut type_: *mut TriggerTypeClass) -> *mut TriggerClass {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_FindOrMakeCount_139)).postfix_inc();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerPoolCount_190)))
        {
            'for_body: {
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerPool_189))
                    [(i) as usize]
                    .Class)
                    == (type_))
                {
                    return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerPool_189))
                        [(i) as usize] as *mut TriggerClass);
                }
            }
            i.postfix_inc();
        }
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerPoolCount_190)) >= (64)) {
        return std::ptr::null_mut();
    }
    let mut t: *mut TriggerClass =
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerPool_189))
            [(*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerPoolCount_190)) as usize]
            as *mut TriggerClass);
    (*t).Id = (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerPoolCount_190));
    (*t).Class = type_;
    (*t).AttachCount = 0;
    (*t).Cell = (-1_i32 as i16);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerPoolCount_190)).postfix_inc();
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
impl CellClass {
    pub unsafe fn Is_Mapped(this: *const Self, mut house: *mut HouseClass) -> bool {
        return (((((*this).MappedMask) >> (unsafe { House_Bit_192(house) })) & (1_u32))
            != (0_u32));
    }
}
impl CellClass {
    pub unsafe fn Is_Visible(this: *const Self, mut house: *mut HouseClass) -> bool {
        return (((((*this).VisibleMask) >> (unsafe { House_Bit_192(house) })) & (1_u32))
            != (0_u32));
    }
}
impl CellClass {
    pub unsafe fn Set_Mapped(this: *mut Self, mut house: *mut HouseClass, mut set: bool) {
        let mut bit: u32 = ((1_u32) << (unsafe { House_Bit_192(house) }));
        if set {
            (*this).MappedMask |= bit;
        } else {
            (*this).MappedMask &= !bit;
        }
    }
}
impl CellClass {
    pub unsafe fn Set_Visible(this: *mut Self, mut house: *mut HouseClass, mut set: bool) {
        let mut bit: u32 = ((1_u32) << (unsafe { House_Bit_192(house) }));
        if set {
            (*this).VisibleMask |= bit;
        } else {
            (*this).VisibleMask &= !bit;
        }
    }
}
impl CellClass {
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
}
impl CellClass {
    pub unsafe fn Is_Spot_Free(this: *const Self, mut spot: i32) -> bool {
        if ((spot) < (0)) || ((spot) > (4)) {
            return false;
        }
        return (*this).SpotFree[(spot) as usize];
    }
}
impl CellClass {
    pub unsafe fn Closest_Free_Spot(this: *const Self, mut coord: u32, mut any: bool) -> u32 {
        return if (*this).HasClosestFree {
            (*this).ClosestFreeValue
        } else {
            coord
        };
    }
}
impl CellClass {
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
}
impl CellClass {
    pub unsafe fn Redraw_Objects(this: *mut Self, mut forced: bool) {
        (*this).RedrawCount.postfix_inc();
        (*this).LastRedrawArg = if forced { 1 } else { 0 };
    }
}
impl CellClass {
    pub unsafe fn Draw_It_16(this: *mut Self, mut x: i32, mut y: i32) {
        (*this).DrawCount.postfix_inc();
        (*this).LastDrawX = x;
        (*this).LastDrawY = y;
        (*this).LastDrawFlag = 0;
    }
}
impl CellClass {
    pub unsafe fn Draw_It_17(this: *mut Self, mut x: i32, mut y: i32, mut flag: bool) {
        (*this).DrawCount.postfix_inc();
        (*this).LastDrawX = x;
        (*this).LastDrawY = y;
        (*this).LastDrawFlag = if flag { 1 } else { 0 };
    }
}
impl GraphicBufferClass {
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
}
impl GraphicBufferClass {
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
}
impl GraphicBufferClass {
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
}
impl GraphicBufferClass {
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
pub static mut SeenBuff_68: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut HidPage_69: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut SeenPage_70: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut LogicPageStorage_193: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut LogicPage_71: std::cell::LazyCell<*mut GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPageStorage_193))
            as *mut GraphicBufferClass)
    });
pub static mut GamePalette_72: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: PaletteClass = <PaletteClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut OriginalPalette_73: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: PaletteClass = <PaletteClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut ColorRemaps_74: std::cell::LazyCell<[RemapControlType; 11]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 11, _>(|_| {
            let mut __v: RemapControlType = <RemapControlType>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_PaletteBuildCount_135)).postfix_inc();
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_PaletteBuildCount_135)).postfix_inc();
    if (!(!(cols).is_null())) || (!(!(table).is_null())) {
        return;
    }
    {
        let mut e: i32 = 0;
        'loop_: while ((e) < (count)) {
            'for_body: {
                {
                    let mut i: i32 = 0;
                    'loop_: while ((i) < (256)) {
                        'for_body: {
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
pub static mut Theaters_75: std::cell::LazyCell<[TheaterDataType; 3]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            TheaterDataType {
                Name: std::mem::transmute(*b"TEMPERATE\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"TEMPERATE\0"),
                Suffix: [0 as libc::c_char; 4],
            },
            TheaterDataType {
                Name: std::mem::transmute(*b"SNOW\0\0\0\0\0\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"SNOW\0\0\0\0\0\0"),
                Suffix: [0 as libc::c_char; 4],
            },
            TheaterDataType {
                Name: std::mem::transmute(*b"INTERIOR\0\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"INTERIOR\0\0"),
                Suffix: [0 as libc::c_char; 4],
            },
        ]
    });
pub static mut TheaterBufferObj_201: std::cell::LazyCell<Buffer> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: Buffer = <Buffer>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut TheaterBuffer_76: std::cell::LazyCell<*mut Buffer> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterBufferObj_201))
            as *mut Buffer)
    });
pub static mut FastKey_77: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut LastTheater_78: std::cell::LazyCell<TheaterType> =
    std::cell::LazyCell::new(|| unsafe { TheaterType_THEATER_NONE });
pub static mut TheaterData_80: std::cell::LazyCell<*mut MFCD> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut DummyIconset_202: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 256] });
pub static mut DummyIconsetInit_203: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub unsafe fn Dummy_Iconset_Ptr_204() -> *mut u8 {
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut DummyIconsetInit_203)) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (256)) {
                'for_body: {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut DummyIconset_202))
                        [(i) as usize] = (i as u8);
                }
                i.postfix_inc();
            }
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut DummyIconsetInit_203)) = true;
    }
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut DummyIconset_202)).as_mut_ptr();
}
impl MFCD {}
impl MFCD {
    pub unsafe fn Cache(this: *mut Self, mut buffer: *mut ::libc::c_void) -> bool {
        (*this).CacheCount.postfix_inc();
        return (((*this).CacheResult) != (0));
    }
}
impl MFCD {
    pub unsafe fn Retrieve(mut name: *const libc::c_char) -> *const ::libc::c_void {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_RetrieveCount_136)).postfix_inc();
        (unsafe {
            let _dst: *mut libc::c_char =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_LastRetrieveName_137))
                    .as_mut_ptr();
            let _cap: i32 = (::std::mem::size_of::<[libc::c_char; 64]>() as i32);
            Copy_Name_79(_dst, name, _cap)
        });
        return ((unsafe { Dummy_Iconset_Ptr_204() }) as *const ::libc::c_void);
    }
}
impl RawFileClass {}
pub unsafe fn Load_Alloc_Data_205(file: *mut RawFileClass) -> *const ::libc::c_void {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_LoadAllocCount_138)).postfix_inc();
    return ((unsafe { Dummy_Iconset_Ptr_204() }) as *const ::libc::c_void);
}
pub static mut INISection_206: std::cell::LazyCell<[[libc::c_char; 32]; 256]> =
    std::cell::LazyCell::new(|| unsafe { [[(0 as libc::c_char); 32]; 256] });
pub static mut INIEntry_207: std::cell::LazyCell<[[libc::c_char; 64]; 256]> =
    std::cell::LazyCell::new(|| unsafe { [[(0 as libc::c_char); 64]; 256] });
pub static mut INIValue_208: std::cell::LazyCell<[i32; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 256] });
pub static mut INITrig_209: std::cell::LazyCell<[*mut TriggerTypeClass; 256]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 256] });
pub static mut INICount_210: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn INI_Find_211(
    mut section: *const libc::c_char,
    mut entry: *const libc::c_char,
) -> i32 {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut INICount_210))) {
            'for_body: {
                if ((libc::strcmp(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut INISection_206))
                        [(i) as usize]
                        .as_mut_ptr())
                    .cast_const(),
                    section,
                )) == (0))
                    && ((libc::strcmp(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut INIEntry_207))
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
    mut section: *const libc::c_char,
    mut entry: *const libc::c_char,
) -> i32 {
    let mut idx: i32 = (unsafe { INI_Find_211(section, entry) });
    if ((idx) >= (0)) {
        return idx;
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut INICount_210)) >= (256)) {
        return -1_i32;
    }
    idx = (*std::cell::LazyCell::force_mut(&mut *&raw mut INICount_210)).postfix_inc();
    (unsafe {
        Copy_Name_79(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut INISection_206))[(idx) as usize]
                .as_mut_ptr(),
            section,
            32,
        )
    });
    (unsafe {
        Copy_Name_79(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut INIEntry_207))[(idx) as usize]
                .as_mut_ptr(),
            entry,
            64,
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut INIValue_208))[(idx) as usize] = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut INITrig_209))[(idx) as usize] =
        std::ptr::null_mut();
    return idx;
}
impl CCINIClass {
    pub unsafe fn Get_Int(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut defvalue: i32,
    ) -> i32 {
        let mut idx: i32 = (unsafe { INI_Find_211(section, entry) });
        return if ((idx) >= (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut INIValue_208))[(idx) as usize]
        } else {
            defvalue
        };
    }
}
impl CCINIClass {
    pub unsafe fn Put_Int(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut value: i32,
    ) {
        let mut idx: i32 = (unsafe { INI_Upsert_212(section, entry) });
        if ((idx) >= (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut INIValue_208))[(idx) as usize] = value;
        }
    }
}
impl CCINIClass {
    pub unsafe fn Get_TheaterType(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut defvalue: TheaterType,
    ) -> TheaterType {
        return ((unsafe { CCINIClass::Get_Int(this, section, entry, (defvalue as i32)) })
            as TheaterType);
    }
}
impl CCINIClass {
    pub unsafe fn Put_TheaterType(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut value: TheaterType,
    ) {
        (unsafe { CCINIClass::Put_Int(this, section, entry, (value as i32)) });
    }
}
impl CCINIClass {
    pub unsafe fn Get_TriggerType(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
    ) -> *mut TriggerTypeClass {
        let mut idx: i32 = (unsafe { INI_Find_211(section, entry) });
        return if ((idx) >= (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut INITrig_209))[(idx) as usize]
        } else {
            std::ptr::null_mut()
        };
    }
}
impl CCINIClass {
    pub unsafe fn Put_TriggerType(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut value: *mut TriggerTypeClass,
    ) {
        let mut idx: i32 = (unsafe { INI_Upsert_212(section, entry) });
        if ((idx) >= (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut INITrig_209))[(idx) as usize] = value;
        }
    }
}
impl CCINIClass {
    pub unsafe fn Entry_Count(this: *const Self, mut section: *const libc::c_char) -> i32 {
        let mut n: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut INICount_210))) {
                'for_body: {
                    if ((libc::strcmp(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut INISection_206))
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
}
impl CCINIClass {
    pub unsafe fn Get_Entry(
        this: *const Self,
        mut section: *const libc::c_char,
        mut index: i32,
    ) -> *const libc::c_char {
        let mut n: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut INICount_210))) {
                'for_body: {
                    if ((libc::strcmp(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut INISection_206))
                            [(i) as usize]
                            .as_mut_ptr())
                        .cast_const(),
                        section,
                    )) != (0))
                    {
                        break 'for_body;
                    }
                    if ((n) == (index)) {
                        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut INIEntry_207))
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
}
pub static mut UUData_213: std::cell::LazyCell<[u8; 32768]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 32768] });
pub static mut UULen_214: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut UUSection_215: std::cell::LazyCell<[libc::c_char; 64]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 64] });
impl CCINIClass {
    pub unsafe fn Get_UUBlock(
        this: *const Self,
        mut section: *const libc::c_char,
        mut buffer: *mut ::libc::c_void,
        mut size: i32,
    ) -> i32 {
        if ((libc::strcmp(
            section,
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut UUSection_215)).as_mut_ptr())
                .cast_const(),
        )) != (0))
            || (!(!(buffer).is_null()))
        {
            return 0;
        }
        let mut n: i32 = if ((*std::cell::LazyCell::force_mut(&mut *&raw mut UULen_214)) < (size)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut UULen_214))
        } else {
            size
        };
        if ((n) > (0)) {
            {
                let mut __tmp_7 = { (n as usize) };
                if __tmp_7 != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut UUData_213)).as_mut_ptr()
                            as *const ::libc::c_void),
                        buffer,
                        __tmp_7,
                    )
                }
                buffer
            };
        }
        return n;
    }
}
impl CCINIClass {
    pub unsafe fn Put_UUBlock(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut buffer: *const ::libc::c_void,
        mut len: i32,
    ) {
        (unsafe {
            let _dst: *mut libc::c_char =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut UUSection_215)).as_mut_ptr();
            let _cap: i32 = (::std::mem::size_of::<[libc::c_char; 64]>() as i32);
            Copy_Name_79(_dst, section, _cap)
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut UULen_214)) =
            if ((len) > (32768)) { 32768 } else { len };
        if (!(buffer).is_null())
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut UULen_214)) > (0))
        {
            {
                let mut __tmp_8 =
                    { ((*std::cell::LazyCell::force_mut(&mut *&raw mut UULen_214)) as usize) };
                if __tmp_8 != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        buffer,
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut UUData_213)).as_mut_ptr()
                            as *mut ::libc::c_void),
                        __tmp_8,
                    )
                }
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut UUData_213)).as_mut_ptr()
                    as *mut ::libc::c_void)
            };
        }
    }
}
impl CCINIClass {
    pub unsafe fn Clear(this: *mut Self, mut section: *const libc::c_char) {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut INICount_210))) {
            if ((libc::strcmp(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut INISection_206))[(i) as usize]
                    .as_mut_ptr())
                .cast_const(),
                section,
            )) == (0))
            {
                {
                    let mut j: i32 = i;
                    'loop_: while (((j) + (1))
                        < (*std::cell::LazyCell::force_mut(&mut *&raw mut INICount_210)))
                    {
                        'for_body: {
                            (unsafe {
                                let _dst: *mut libc::c_char = (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut INISection_206,
                                ))[(j) as usize]
                                    .as_mut_ptr();
                                let _src: *const libc::c_char = ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut INISection_206,
                                ))[((j) + (1)) as usize]
                                    .as_mut_ptr())
                                .cast_const();
                                Copy_Name_79(_dst, _src, 32)
                            });
                            (unsafe {
                                let _dst: *mut libc::c_char =
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut INIEntry_207))
                                        [(j) as usize]
                                        .as_mut_ptr();
                                let _src: *const libc::c_char = ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut INIEntry_207,
                                ))[((j) + (1)) as usize]
                                    .as_mut_ptr())
                                .cast_const();
                                Copy_Name_79(_dst, _src, 64)
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut INIValue_208))
                                [(j) as usize] =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut INIValue_208))
                                    [((j) + (1)) as usize];
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut INITrig_209))
                                [(j) as usize] =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut INITrig_209))
                                    [((j) + (1)) as usize];
                        }
                        j.postfix_inc();
                    }
                }
                (*std::cell::LazyCell::force_mut(&mut *&raw mut INICount_210)).postfix_dec();
            } else {
                i.postfix_inc();
            }
        }
    }
}
impl CCINIClass {
    pub unsafe fn Stub_Set_Int(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut value: i32,
    ) {
        (unsafe { CCINIClass::Put_Int(this, section, entry, value) });
    }
}
impl CCINIClass {
    pub unsafe fn Stub_Set_Entry(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut trigger: *mut TriggerTypeClass,
    ) {
        let mut idx: i32 = (unsafe { INI_Upsert_212(section, entry) });
        if ((idx) >= (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut INITrig_209))[(idx) as usize] = trigger;
        }
    }
}
impl CCINIClass {
    pub unsafe fn Stub_Set_UUBlock(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut data: *const u8,
        mut len: i32,
    ) {
        (unsafe { CCINIClass::Put_UUBlock(this, section, (data as *const ::libc::c_void), len) });
    }
}
impl CCINIClass {
    pub unsafe fn Stub_Count(this: *const Self) -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut INICount_210));
    }
}
impl CCINIClass {
    pub unsafe fn Stub_Int_At(this: *const Self, mut index: i32) -> i32 {
        return if (((index) >= (0))
            && ((index) < (*std::cell::LazyCell::force_mut(&mut *&raw mut INICount_210))))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut INIValue_208))[(index) as usize]
        } else {
            0
        };
    }
}
impl CCINIClass {
    pub unsafe fn Stub_Get_Int(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut defvalue: i32,
    ) -> i32 {
        return (unsafe { CCINIClass::Get_Int(this, section, entry, defvalue) });
    }
}
pub static mut _staging_buffer_81: std::cell::LazyCell<[libc::c_char; 32000]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 32000] });
pub static mut Scen_82: std::cell::LazyCell<ScenarioClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: ScenarioClass = <ScenarioClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Debug_Map_83: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Unshroud_84: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut PassedProximity_85: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut ScenarioInit_86: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ShareAllyVisibility_87: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut GlyphXClientSidebarWidthInLeptons_88: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut WindowList_89: std::cell::LazyCell<[[i32; 9]; 9]> =
    std::cell::LazyCell::new(|| unsafe { [[0_i32; 9]; 9] });
pub static mut Window_90: std::cell::LazyCell<WindowNumberType> =
    std::cell::LazyCell::new(|| unsafe { WindowNumberType_WINDOW_MAIN });
pub unsafe fn Change_Window_216(mut window: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ChangeWindowCount_132)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ChangeWindowLast_133)) = window;
}
pub unsafe fn Reset_Theater_Shapes_217() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ResetTheaterCount_134)).postfix_inc();
}
pub static mut Session_91: std::cell::LazyCell<SessionClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SessionClass = <SessionClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Rule_92: std::cell::LazyCell<RulesClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: RulesClass = <RulesClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Options_93: std::cell::LazyCell<OptionsClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: OptionsClass = <OptionsClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut OutList_94: std::cell::LazyCell<EventListClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: EventListClass = <EventListClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut ChronalVortex_95: std::cell::LazyCell<ChronalVortexClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: ChronalVortexClass = <ChronalVortexClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut KeyboardObj_218: std::cell::LazyCell<KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: KeyboardClass = <KeyboardClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Keyboard_96: std::cell::LazyCell<*mut KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardObj_218))
            as *mut KeyboardClass)
    });
pub static mut Buttons_97: std::cell::LazyCell<*mut GadgetClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
impl MapClass {}
impl MapClass {
    pub unsafe fn One_Time(this: *mut Self) {
        (*this).OneTimeCount.postfix_inc();
        if !((unsafe { VectorClass_CellClass_::Is_Allocated(&raw const (*this).Array) }) != 0) {
            (unsafe { VectorClass_CellClass_::Resize(&raw mut (*this).Array, ((128) * (128))) });
        }
    }
}
impl MapClass {
    pub unsafe fn Init_Clear(this: *mut Self) {
        (*this).InitClearCount.postfix_inc();
        (*this).GIsToRedraw = false;
        (*this).GIsToUpdate = false;
    }
}
impl MapClass {
    pub unsafe fn Init_IO(this: *mut Self) {
        (*this).InitIOCount.postfix_inc();
    }
}
impl MapClass {
    pub unsafe fn Init_Theater(this: *mut Self, mut theater: TheaterType) {
        (*this).InitTheaterCount.postfix_inc();
        (*this).LastTheaterArg = (theater as i32);
    }
}
impl MapClass {
    pub unsafe fn Init(this: *mut Self, mut theater: TheaterType) {
        (*this).InitCount.postfix_inc();
        (*this).LastInitTheater = (theater as i32);
    }
}
impl MapClass {
    pub unsafe fn AI(this: *mut Self, input: *mut KeyNumType, mut x: i32, mut y: i32) {
        (*this).AICount.postfix_inc();
    }
}
impl MapClass {
    pub unsafe fn Draw_It(this: *mut Self, mut complete: bool) {
        (*this).DrawItCount.postfix_inc();
    }
}
impl MapClass {
    pub unsafe fn Flag_To_Redraw(this: *mut Self, mut complete: bool) {
        (*this).FlagRedrawCount.postfix_inc();
        (*this).FlagRedrawLast = if complete { 1 } else { 0 };
        (*this).GIsToRedraw = true;
        if complete {
            (*this).GIsToUpdate = true;
        }
    }
}
impl MapClass {
    pub unsafe fn Add_A_Button(this: *mut Self, gadget: *mut GadgetClass) {
        (*this).AddButtonCount.postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_97)) = (gadget);
    }
}
impl MapClass {
    pub unsafe fn Remove_A_Button(this: *mut Self, gadget: *mut GadgetClass) {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_97)) == (gadget)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_97)) = std::ptr::null_mut();
        }
    }
}
impl MapClass {
    pub unsafe fn Set_Default_Mouse(this: *mut Self, mut mouse: MouseType, mut wsmall: bool) {
        (*this).SetDefaultMouseCount.postfix_inc();
        (*this).LastMouseShape = (mouse as i32);
        (*this).LastMouseSmall = if wsmall { 1 } else { 0 };
    }
}
impl MapClass {
    pub unsafe fn Override_Mouse_Shape(
        this: *mut Self,
        mut mouse: MouseType,
        mut wsmall: bool,
    ) -> bool {
        return false;
    }
}
impl MapClass {
    pub unsafe fn Revert_Mouse_Shape(this: *mut Self) {
        (*this).RevertMouseCount.postfix_inc();
        (*this).LastMouseShape = (MouseType_MOUSE_NORMAL as i32);
    }
}
impl MapClass {
    pub unsafe fn Mouse_Small(this: *mut Self, mut wsmall: bool) {
        (*this).IsSmall = wsmall;
    }
}
impl MapClass {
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
}
impl MapClass {
    pub unsafe fn Close_Object(this: *const Self, mut coord: u32) -> *mut ObjectClass {
        return (*this).CloseObjectValue;
    }
}
impl MapClass {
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
}
impl MapClass {
    pub unsafe fn Read_Binary(this: *mut Self, straw: *mut BufferStraw) -> bool {
        (*this).ReadBinaryCount.postfix_inc();
        return true;
    }
}
impl MapClass {
    pub unsafe fn Write_Binary(this: *mut Self, pipe: *mut BufferPipe) -> i32 {
        (*this).WriteBinaryCount.postfix_inc();
        return (*this).WriteBinaryValue;
    }
}
pub static mut Map_124: std::cell::LazyCell<DisplayClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: DisplayClass = <DisplayClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
impl DisplayClass {
    pub unsafe fn Get_Mouse_Shape(this: *const Self) -> MouseType {
        return MouseType_MOUSE_NORMAL;
    }
}
pub unsafe fn Stub_Reset_Recorders_219() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MouseX_98)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MouseY_99)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ShiftDown_100)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_TargetLegalFlag_101)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_AsObjectPtr_102)) = std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_TypeInitCount_103)) = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_TypeInitLast_125))
                    [(i) as usize] = 0;
            }
            i.postfix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_HideMouseCount_126)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ShowMouseCount_127)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SpeakCount_128)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SpeakLast_129)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_GlyphXCount_130)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_GlyphXChecksum_131)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ChangeWindowCount_132)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ChangeWindowLast_133)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ResetTheaterCount_134)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_PaletteBuildCount_135)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_RetrieveCount_136)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_LastRetrieveName_137))[(0) as usize] =
        (0 as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_LoadAllocCount_138)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_FindOrMakeCount_139)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_UnselectAllCount_140)) = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (32)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_BenchCounts_141))
                    [(i) as usize] = 0;
            }
            i.postfix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_RandomIndex_142)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_RandomValueCount_144)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_StringWidthPerChar_145)) = 8;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_StringWidthOverride_146)) = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DrawShapeCount_147)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DrawShapeLastNum_148)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DrawShapeLastX_149)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DrawShapeLastY_150)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DrawShapeLastWindow_151)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DrawShapeLastFlags_152)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut INICount_210)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut UULen_214)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut UUSection_215))[(0) as usize] =
        (0 as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerPoolCount_190)) = 0;
    (unsafe {
        EventListClass::Stub_Reset(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_94)),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ChronalVortex_95)).SetRedrawCount = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ChronalVortex_95)).RenderCount = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_93)).FixupCount = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardObj_218)).MouseQX = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardObj_218)).MouseQY = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (64)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeStubTable_181))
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
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayStubTable_180))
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
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MouseX_98)) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MouseY_99)) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ShiftDown_100)) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_TargetLegalFlag_101)) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_TypeInitCount_103)) as i64);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                vals[(n.postfix_inc()) as usize] =
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_TypeInitLast_125))
                        [(i) as usize] as i64);
            }
            i.postfix_inc();
        }
    }
    vals[(n.postfix_inc()) as usize] =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_HideMouseCount_126)) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ShowMouseCount_127)) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SpeakCount_128)) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SpeakLast_129)) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_GlyphXCount_130)) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_GlyphXChecksum_131)) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ChangeWindowCount_132)) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ChangeWindowLast_133)) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ResetTheaterCount_134)) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_PaletteBuildCount_135)) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_RetrieveCount_136)) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_LoadAllocCount_138)) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_FindOrMakeCount_139)) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_UnselectAllCount_140)) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_BenchCounts_141))
            [(BenchType_BENCH_TACTICAL) as usize] as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_BenchCounts_141))
            [(BenchType_BENCH_OBJECTS) as usize] as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_BenchCounts_141))
            [(BenchType_BENCH_SHROUD) as usize] as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut ChronalVortex_95)).SetRedrawCount as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut ChronalVortex_95)).RenderCount as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_93)).FixupCount as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_94)).AddCount as i64);
    vals[(n.postfix_inc()) as usize] = ((*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_94))
        .Last
        .Type as i64);
    vals[(n.postfix_inc()) as usize] = ((*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_94))
        .Last
        .Param1 as i64);
    vals[(n.postfix_inc()) as usize] = ((*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_94))
        .Last
        .Param2 as i64);
    vals[(n.postfix_inc()) as usize] =
        ((!((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_AsObjectPtr_102)).is_null()))
            as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_RandomIndex_142)) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DrawShapeCount_147)) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DrawShapeLastNum_148)) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DrawShapeLastX_149)) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DrawShapeLastY_150)) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DrawShapeLastWindow_151)) as i64);
    vals[(n.postfix_inc()) as usize] =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DrawShapeLastFlags_152)) as i64);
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
        return ((1) + ((*std::cell::LazyCell::force_mut(&mut *&raw mut INICount_210)) * (4)));
    }
    (*out.offset((n.postfix_inc()) as isize)) =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut INICount_210)) as i64);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut INICount_210)))
            && (((n) + (3)) < (len))
        {
            'for_body: {
                let mut h1: i64 = 0_i64;
                let mut h2: i64 = 0_i64;
                {
                    let mut p: *const libc::c_char =
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut INISection_206))
                            [(i) as usize]
                            .as_mut_ptr())
                        .cast_const();
                    'loop_: while ((*p) != 0) {
                        'for_body: {
                            h1 = (((h1) * (31_i64)) + (((*p) as u8) as i64));
                        }
                        p.postfix_inc();
                    }
                }
                {
                    let mut p: *const libc::c_char =
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut INIEntry_207))
                            [(i) as usize]
                            .as_mut_ptr())
                        .cast_const();
                    'loop_: while ((*p) != 0) {
                        'for_body: {
                            h2 = (((h2) * (31_i64)) + (((*p) as u8) as i64));
                        }
                        p.postfix_inc();
                    }
                }
                (*out.offset((n.postfix_inc()) as isize)) = h1;
                (*out.offset((n.postfix_inc()) as isize)) = h2;
                (*out.offset((n.postfix_inc()) as isize)) =
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut INIValue_208))[(i) as usize]
                        as i64);
                (*out.offset((n.postfix_inc()) as isize)) =
                    (if !((*std::cell::LazyCell::force_mut(&mut *&raw mut INITrig_209))
                        [(i) as usize])
                        .is_null()
                    {
                        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut INITrig_209))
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
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut UULen_214)) as i64);
    let mut hu: i64 = 0_i64;
    {
        let mut p: *const libc::c_char =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut UUSection_215)).as_mut_ptr())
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
        'loop_: while (((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut UULen_214)))
            && ((i) < (64)))
            && ((n) < (len))
        {
            'for_body: {
                (*out.offset((n.postfix_inc()) as isize)) =
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut UUData_213))[(i) as usize]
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_const_ObjectTypeClass_ptr_ {
    Data: *mut *const ObjectTypeClass,
    ActiveCount: i32,
    Capacity_: i32,
    GrowthStep: i32,
}
impl DynamicVectorClass_const_ObjectTypeClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Add(this: *mut Self, object: *const *const ObjectTypeClass) -> i32 {
        if (((*this).ActiveCount) >= ((*this).Capacity_)) {
            let mut nc: i32 = if (((*this).Capacity_) > (0)) {
                (((*this).Capacity_) * (2))
            } else {
                (*this).GrowthStep
            };
            if ((nc) < (1)) {
                nc = 1;
            }
            let mut nd: *mut *const ObjectTypeClass = ((libcc2rs::malloc_unsafe(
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
            libcc2rs::free_unsafe(((*this).Data as *mut ::libc::c_void));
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
impl DefaultConstructibleUnsafe for DynamicVectorClass_const_ObjectTypeClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Data).write(std::ptr::null_mut());
        (&raw mut (*this).ActiveCount).write(0);
        (&raw mut (*this).Capacity_).write(0);
        (&raw mut (*this).GrowthStep).write(16);
    }
}
impl Default for DynamicVectorClass_const_ObjectTypeClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_const_ObjectTypeClass_ptr_ =
                    <DynamicVectorClass_const_ObjectTypeClass_ptr_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
impl DynamicVectorArrayClass_ObjectClass_ptr__20__0_ {
    pub unsafe fn Raw_15(this: *mut Self) -> *mut DynamicVectorClass_ObjectClass_ptr_ {
        return &mut (*this).Collection[((*this).Active) as usize];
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
impl DefaultConstructibleUnsafe for DisplayClass {
    unsafe fn default_constructor(this: *mut Self) {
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
        (&raw mut (*this).PendingHouse).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).TacPixelX).write(0);
        (&raw mut (*this).TacPixelY).write(0);
        (&raw mut (*this).DesiredTacticalCoord).write(0_u32);
        (&raw mut (*this).IsToRedraw).write((true as u32));
        (&raw mut (*this).IsRepairMode).write((false as u32));
        (&raw mut (*this).IsSellMode).write((false as u32));
        (&raw mut (*this).IsTargettingMode).write(SpecialWeaponType_SPC_NONE);
        (&raw mut (*this).IsRubberBand).write((false as u32));
        (&raw mut (*this).IsTentative).write((false as u32));
        (&raw mut (*this).IsShadowPresent).write((false as u32));
        (&raw mut (*this).BandX).write(0);
        (&raw mut (*this).BandY).write(0);
        (&raw mut (*this).NewX).write(0);
        (&raw mut (*this).NewY).write(0);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 1024]);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ShadowShapes_120)) = std::ptr::null();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TransIconset_115)) = std::ptr::null();
        (unsafe { DisplayClass::Set_View_Dimensions(this, 0, 8, ((320) / (24)), ((200) / (24))) });
    }
}
pub static mut Layer_104: std::cell::LazyCell<[LayerClass; 4]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 4, _>(|_| {
            let mut __v: LayerClass = <LayerClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut FadingBrighten_105: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 256] });
pub static mut FadingShade_106: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 256] });
pub static mut FadingWayDark_107: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 256] });
pub static mut FadingLight_108: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 256] });
pub static mut FadingGreen_109: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 256] });
pub static mut FadingYellow_110: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 256] });
pub static mut FadingRed_111: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 256] });
pub static mut TranslucentTable_112: std::cell::LazyCell<[u8; 3584]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 3584] });
pub static mut WhiteTranslucentTable_113: std::cell::LazyCell<[u8; 512]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 512] });
pub static mut MouseTranslucentTable_114: std::cell::LazyCell<[u8; 1280]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 1280] });
pub static mut TransIconset_115: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut UnitShadow_116: std::cell::LazyCell<[u8; 512]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 512] });
pub static mut UnitShadowAir_117: std::cell::LazyCell<[u8; 512]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 512] });
pub static mut SpecialGhost_118: std::cell::LazyCell<[u8; 512]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 512] });
static mut ShadowShapes_120: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
static mut ShadowTrans_121: std::cell::LazyCell<[u8; 1280]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 1280] });
static mut CellRedraw_122: std::cell::LazyCell<BooleanVectorClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BooleanVectorClass = <BooleanVectorClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut TacButton_119: std::cell::LazyCell<DisplayClass_TacticalClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: DisplayClass_TacticalClass = <DisplayClass_TacticalClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
static mut IgnoreViewConstraints_123: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut TEX_X_223: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut TEX_Y_224: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 6 });
pub static mut TEX_W_225: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 14 });
impl DisplayClass {
    pub unsafe fn One_Time(this: *mut Self) {
        (unsafe { MapClass::One_Time(this) });
        (unsafe {
            BooleanVectorClass::Resize(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CellRedraw_122)),
                (((128) * (128)) as u32),
            )
        });
        {
            let mut layer: LayerType = LayerType_LAYER_FIRST;
            'loop_: while ((layer as i32) < (LayerType_LAYER_COUNT as i32)) {
                'for_body: {
                    (unsafe {
                        LayerClass::One_Time(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Layer_104))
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TransIconset_115)) =
            (unsafe { MFCD::Retrieve(c"TRANS.ICN".as_ptr()) });
        object_unsafe!(file, RawFileClass(c"SHADOW.SHP".as_ptr()));
        if (unsafe { RawFileClass::Is_Available(&raw const file) }) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShadowShapes_120)) =
                (unsafe { Load_Alloc_Data_205(&mut file) });
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ShadowShapes_120)) =
                (unsafe { MFCD::Retrieve(c"SHADOW.SHP".as_ptr()) });
        }
        (unsafe { DisplayClass::Set_View_Dimensions(this, 0, 0, -1_i32, -1_i32) });
    }
}
impl DisplayClass {
    pub unsafe fn Init_Clear(this: *mut Self) {
        (unsafe { MapClass::Init_Clear(this) });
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
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Layer_104))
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
}
impl DisplayClass {
    pub unsafe fn Init_IO(this: *mut Self) {
        (unsafe { MapClass::Init_IO(this) });
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_83)) {
            (unsafe {
                GadgetClass::Zap(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TacButton_119)),
                )
            });
            (unsafe {
                MapClass::Add_A_Button(
                    this,
                    &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TacButton_119)),
                )
            });
        }
    }
}
impl DisplayClass {
    pub unsafe fn Init_Theater(this: *mut Self, mut theater: TheaterType) {
        let mut fullname: [libc::c_char; 16] = [(0 as libc::c_char); 16];
        (unsafe { MapClass::Init_Theater(this, theater) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_82)).Theater = theater;
        (unsafe {
            sprintf_233(
                fullname.as_mut_ptr(),
                c"%s.MIX".as_ptr(),
                Box::new([
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut Theaters_75))
                        [(theater) as usize]
                        .Root
                        .as_ptr())
                    .into(),
                ]),
            )
        });
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_82)).Theater as i32)
            != ((*std::cell::LazyCell::force_mut(&mut *&raw mut LastTheater_78)) as i32))
        {
            if !((*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterData_80)).is_null()) {
                {
                    let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterData_80));
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterData_80)) = {
                let __p: *mut MFCD = Box::leak(Box::new(<MFCD>::zero_init()));
                MFCD::construct_1(
                    __p,
                    (fullname.as_mut_ptr()).cast_const(),
                    ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FastKey_77))
                        as *mut *mut ::libc::c_void) as *mut ::libc::c_void),
                );
                __p
            };
            ();
            let mut theaterload: bool = (unsafe {
                MFCD::Cache(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterData_80))),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterBuffer_76))
                        as *mut ::libc::c_void),
                )
            });
            ();
        }
        (unsafe {
            sprintf_233(
                fullname.as_mut_ptr(),
                c"%s.PAL".as_ptr(),
                Box::new([
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut Theaters_75))
                        [(theater) as usize]
                        .Root
                        .as_ptr())
                    .into(),
                ]),
            )
        });
        let mut ptr: *const PaletteClass =
            ((unsafe { MFCD::Retrieve((fullname.as_mut_ptr()).cast_const()) })
                as *mut PaletteClass)
                .cast_const();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_72)) = (*ptr);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut OriginalPalette_73)) =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_72));
        (unsafe {
            Build_Fading_Table_195(
                (unsafe {
                    PaletteClass::Get_Data_2(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_72)),
                    )
                })
                .cast_const(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingGreen_109)).as_mut_ptr(),
                (ColorType_GREEN as i32),
                110,
            )
        });
        (unsafe {
            Build_Fading_Table_195(
                (unsafe {
                    PaletteClass::Get_Data_2(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_72)),
                    )
                })
                .cast_const(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingYellow_110)).as_mut_ptr(),
                (ColorType_YELLOW as i32),
                140,
            )
        });
        (unsafe {
            Build_Fading_Table_195(
                (unsafe {
                    PaletteClass::Get_Data_2(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_72)),
                    )
                })
                .cast_const(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingRed_111)).as_mut_ptr(),
                (ColorType_RED as i32),
                140,
            )
        });
        (unsafe {
            Build_Translucent_Table_199(
                &(*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_72)),
                (&(*std::cell::LazyCell::force_mut(&mut *&raw mut MouseCols_226))[(0) as usize]
                    as *const TLucentType),
                4,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MouseTranslucentTable_114))
                    .as_mut_ptr(),
            )
        });
        (unsafe {
            Build_Translucent_Table_199(
                &(*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_72)),
                (&(*std::cell::LazyCell::force_mut(&mut *&raw mut MagicCols_227))[(0) as usize]
                    as *const TLucentType),
                13,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TranslucentTable_112)).as_mut_ptr(),
            )
        });
        (unsafe {
            Build_Translucent_Table_199(
                &(*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_72)),
                (&(*std::cell::LazyCell::force_mut(&mut *&raw mut WhiteCols_228))[(0) as usize]
                    as *const TLucentType),
                1,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut WhiteTranslucentTable_113))
                    .as_mut_ptr(),
            )
        });
        (unsafe {
            Build_Translucent_Table_199(
                &(*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_72)),
                (&(*std::cell::LazyCell::force_mut(&mut *&raw mut ShadowCols_229))[(0) as usize]
                    as *const TLucentType),
                4,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ShadowTrans_121)).as_mut_ptr(),
            )
        });
        (unsafe {
            Conquer_Build_Translucent_Table_200(
                &(*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_72)),
                (&(*std::cell::LazyCell::force_mut(&mut *&raw mut UShadowColsAir_231))[(0) as usize]
                    as *const TLucentType),
                1,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitShadowAir_117)).as_mut_ptr(),
            )
        });
        {
            if ::std::mem::size_of::<[u8; 256]>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_74))
                        [(PlayerColorType_PCOLOR_GOLD) as usize]
                        .RemapTable
                        .as_mut_ptr() as *const ::libc::c_void),
                    ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitShadowAir_117))
                        [(256) as usize] as *mut u8) as *mut ::libc::c_void),
                    ::std::mem::size_of::<[u8; 256]>(),
                )
            }
            ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitShadowAir_117))
                [(256) as usize] as *mut u8) as *mut ::libc::c_void)
        };
        if ((theater as i32) == (TheaterType_THEATER_SNOW as i32)) {
            (unsafe {
                Conquer_Build_Translucent_Table_200(
                    &(*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_72)),
                    (&(*std::cell::LazyCell::force_mut(&mut *&raw mut UShadowColsSnow_232))
                        [(0) as usize] as *const TLucentType),
                    1,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitShadow_116)).as_mut_ptr(),
                )
            });
        } else {
            (unsafe {
                Conquer_Build_Translucent_Table_200(
                    &(*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_72)),
                    (&(*std::cell::LazyCell::force_mut(&mut *&raw mut UShadowCols_230))
                        [(0) as usize] as *const TLucentType),
                    1,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitShadow_116)).as_mut_ptr(),
                )
            });
        }
        if ((theater as i32) == (TheaterType_THEATER_SNOW as i32)) {
            (unsafe {
                Conquer_Build_Fading_Table_196(
                    &(*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_72)),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingShade_106)).as_mut_ptr(),
                    (ColorType_BLACK as i32),
                    75,
                )
            });
        } else {
            (unsafe {
                Conquer_Build_Fading_Table_196(
                    &(*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_72)),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingShade_106)).as_mut_ptr(),
                    (ColorType_BLACK as i32),
                    130,
                )
            });
        }
        (unsafe {
            Conquer_Build_Fading_Table_196(
                &(*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_72)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingLight_108)).as_mut_ptr(),
                (ColorType_WHITE as i32),
                85,
            )
        });
        (unsafe {
            Conquer_Build_Fading_Table_196(
                &(*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_72)),
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialGhost_118))
                    [(256) as usize] as *mut u8),
                (ColorType_BLACK as i32),
                100,
            )
        });
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (256)) {
                'for_body: {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialGhost_118))
                        [(index) as usize] = 0_u8;
                }
                index.postfix_inc();
            }
        }
        (unsafe {
            Make_Fading_Table_197(
                &(*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_72)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingBrighten_105)).as_mut_ptr(),
                (ColorType_WHITE as i32),
                25,
            )
        });
        (unsafe {
            Make_Fading_Table_197(
                &(*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_72)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingWayDark_107)).as_mut_ptr(),
                (ColorType_GREY as i32),
                192,
            )
        });
        (unsafe {
            OptionsClass::Fixup_Palette(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_93)),
            )
        });
    }
}
static mut MouseCols_226: std::cell::LazyCell<[TLucentType; 4]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
static mut MagicCols_227: std::cell::LazyCell<[TLucentType; 13]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
static mut WhiteCols_228: std::cell::LazyCell<[TLucentType; 1]> =
    std::cell::LazyCell::new(|| unsafe {
        [TLucentType {
            Source: 1,
            Dest: (ColorType_WHITE as i32),
            Translucency: 80,
            Padding: 0,
        }]
    });
static mut ShadowCols_229: std::cell::LazyCell<[TLucentType; 4]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
static mut UShadowCols_230: std::cell::LazyCell<[TLucentType; 1]> =
    std::cell::LazyCell::new(|| unsafe {
        [TLucentType {
            Source: (ColorType_LTGREEN as i32),
            Dest: (ColorType_BLACK as i32),
            Translucency: 130,
            Padding: 0,
        }]
    });
static mut UShadowColsAir_231: std::cell::LazyCell<[TLucentType; 1]> =
    std::cell::LazyCell::new(|| unsafe {
        [TLucentType {
            Source: (ColorType_LTGREEN as i32),
            Dest: (ColorType_WHITE as i32),
            Translucency: 0,
            Padding: 0,
        }]
    });
static mut UShadowColsSnow_232: std::cell::LazyCell<[TLucentType; 1]> =
    std::cell::LazyCell::new(|| unsafe {
        [TLucentType {
            Source: (ColorType_LTGREEN as i32),
            Dest: (ColorType_BLACK as i32),
            Translucency: 75,
            Padding: 0,
        }]
    });
impl DisplayClass {
    pub unsafe fn Text_Overlap_List(
        this: *const Self,
        mut text: *const libc::c_char,
        mut x: i32,
        mut y: i32,
    ) -> *const i16 {
        let mut count: i32 = (((::std::mem::size_of::<[i16; 60]>() as usize)
            .wrapping_div((::std::mem::size_of::<i16>() as usize)))
            as i32);
        if !((text).is_null()) {
            let mut ptr: *mut i16 =
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut _list_234))[(0) as usize]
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
                                    'loop_: while ((xx) <= (unsafe { Cell_X_27(lr) })) {
                                        'for_body: {
                                            (*ptr.postfix_inc()) =
                                                ((((unsafe { XY_Cell_29(xx, yy) }) as i32)
                                                    - ((unsafe {
                                                        Coord_Cell_33((*this).TacticalCoord)
                                                    })
                                                        as i32))
                                                    as i16);
                                            count.postfix_dec();
                                            if ((count) < (2)) {
                                                break 'loop_;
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
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut _list_234)).as_mut_ptr())
            .cast_const();
    }
}
static mut _list_234: std::cell::LazyCell<[i16; 60]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16; 60] });
impl DisplayClass {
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
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut SeenBuff_68,
                            )),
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
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut SeenBuff_68,
                            )),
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_89))
            [(WindowNumberType_WINDOW_TACTICAL) as usize][(WindowIndexType_WINDOWX) as usize] = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_89))
            [(WindowNumberType_WINDOW_TACTICAL) as usize][(WindowIndexType_WINDOWY) as usize] = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_89))
            [(WindowNumberType_WINDOW_TACTICAL) as usize][(WindowIndexType_WINDOWWIDTH) as usize] =
            (unsafe { Lepton_To_Pixel_44((*this).TacLeptonWidth) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_89))
            [(WindowNumberType_WINDOW_TACTICAL) as usize]
            [(WindowIndexType_WINDOWHEIGHT) as usize] =
            (unsafe { Lepton_To_Pixel_44((*this).TacLeptonHeight) });
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Window_90)) as i32)
            == (WindowNumberType_WINDOW_TACTICAL as i32))
        {
            (unsafe { Change_Window_216(0) });
            (unsafe {
                Change_Window_216(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut Window_90)) as i32),
                )
            });
        }
        (*this).IsToRedraw = (true as u32);
        (unsafe { MapClass::Flag_To_Redraw(this, false) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TacButton_119)).X = (*this).TacPixelX;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TacButton_119)).Y = (*this).TacPixelY;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TacButton_119)).Width =
            (unsafe { Lepton_To_Pixel_44((*this).TacLeptonWidth) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TacButton_119)).Height =
            (unsafe { Lepton_To_Pixel_44((*this).TacLeptonHeight) });
    }
}
impl DisplayClass {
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
                let mut __tmp_0 = { (list as *const ::libc::c_void) };
                if ::std::mem::size_of::<[i16; 50]>() != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        __tmp_0,
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut _list_235)).as_mut_ptr()
                            as *mut ::libc::c_void),
                        ::std::mem::size_of::<[i16; 50]>(),
                    )
                }
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut _list_235)).as_mut_ptr()
                    as *mut ::libc::c_void)
            };
            (*this).CursorSize = ((*std::cell::LazyCell::force_mut(&mut *&raw mut _list_235))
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
}
static mut _list_235: std::cell::LazyCell<[i16; 50]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16; 50] });
impl DisplayClass {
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
            == ((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_56))).Class).House
                as i32))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PassedProximity_85)) = false;
        }
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_83)) {
            return (true);
        }
        if ((list).is_null()) || ((trycell as i32) == (0)) {
            return (true);
        }
        if ((object).is_null())
            || (((unsafe { ObjectTypeClass::What_Am_I(&raw const (*object)) }) as i32)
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
                if !(unsafe { MapClass::In_Radar(this, cell) }) {
                    retval = (false as i32);
                    noradar = true;
                    break;
                }
                {
                    let mut facing: FacingType = FacingType_FACING_FIRST;
                    'loop_: while ((facing as i32) < (FacingType_FACING_COUNT as i32)) {
                        'for_body: {
                            let mut newcell: i16 = (unsafe { Adjacent_Cell_49(cell, facing) });
                            if !(unsafe { MapClass::In_Radar(this, newcell) }) {
                                break 'for_body;
                            }
                            let mut base: *mut BuildingClass = (unsafe {
                                CellClass::Cell_Building(
                                    &raw const (*(unsafe {
                                        MapClass::operator_index_28(&raw const (*this), newcell)
                                    })),
                                )
                            });
                            if ((*building).IsWall)
                                || ((((*(unsafe {
                                    MapClass::operator_index_28(&raw const (*this), newcell)
                                }))
                                .Smudge as i32)
                                    != (SmudgeType_SMUDGE_NONE as i32))
                                    && ((*(unsafe {
                                        SmudgeTypeClass::As_Reference(
                                            (*(unsafe {
                                                MapClass::operator_index_28(
                                                    &raw const (*this),
                                                    newcell,
                                                )
                                            }))
                                            .Smudge,
                                        )
                                    }))
                                    .IsBib))
                            {
                                if (((*(unsafe {
                                    MapClass::operator_index_28(&raw const (*this), newcell)
                                }))
                                .Owner as i32)
                                    == (house as i32))
                                {
                                    retval = (true as i32);
                                    break 'loop_;
                                }
                            }
                            if ((!((base).is_null()))
                                && (((*(*(*base).House).Class).House as i32) == (house as i32)))
                                && ((*(*base).Class).IsBase)
                            {
                                retval = (true as i32);
                                break 'loop_;
                            }
                            if ((retval) != (-1_i32)) {
                                break 'loop_;
                            }
                            {
                                let mut newface: FacingType = FacingType_FACING_N;
                                'loop_: while ((newface as i32) < (FacingType_FACING_COUNT as i32))
                                {
                                    'for_body: {
                                        let mut newercell: i16 =
                                            (unsafe { Adjacent_Cell_49(newcell, newface) });
                                        if ((*building).IsWall)
                                            || ((((*(unsafe {
                                                MapClass::operator_index_28(
                                                    &raw const (*this),
                                                    newercell,
                                                )
                                            }))
                                            .Smudge
                                                as i32)
                                                != (SmudgeType_SMUDGE_NONE as i32))
                                                && ((*(unsafe {
                                                    SmudgeTypeClass::As_Reference(
                                                        (*(unsafe {
                                                            MapClass::operator_index_28(
                                                                &raw const (*this),
                                                                newercell,
                                                            )
                                                        }))
                                                        .Smudge,
                                                    )
                                                }))
                                                .IsBib))
                                        {
                                            if (((*(unsafe {
                                                MapClass::operator_index_28(
                                                    &raw const (*this),
                                                    newercell,
                                                )
                                            }))
                                            .Owner
                                                as i32)
                                                == (house as i32))
                                            {
                                                retval = (true as i32);
                                                break 'loop_;
                                            }
                                        }
                                        let mut newbase: *mut TechnoClass = (unsafe {
                                            CellClass::Cell_Techno(
                                                &raw const (*(unsafe {
                                                    MapClass::operator_index_28(
                                                        &raw const (*this),
                                                        newercell,
                                                    )
                                                })),
                                            )
                                        });
                                        if (((!((newbase).is_null()))
                                            && (((unsafe {
                                                ObjectClass::What_Am_I(&raw const (*newbase))
                                            })
                                                as i32)
                                                == (RTTIType_RTTI_BUILDING as i32)))
                                            && (((*(*(*newbase).House).Class).House as i32)
                                                == (house as i32)))
                                            && ((*(*(newbase as *const BuildingClass)).Class)
                                                .IsBase)
                                        {
                                            retval = (true as i32);
                                            break 'loop_;
                                        }
                                    }
                                    (unsafe {
                                        let _n: *mut FacingType = &mut newface;
                                        operator_post_inc_7(_n, 0)
                                    });
                                }
                            }
                            if ((retval) != (-1_i32)) {
                                break 'loop_;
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
            == ((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_56))).Class).House
                as i32))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PassedProximity_85)) =
                ((retval) != (false as i32));
        }
        if ((!(retval != 0)) && (!(noradar)))
            && (((unsafe { ObjectTypeClass::What_Am_I(&raw const (*object)) }) as i32)
                == (RTTIType_RTTI_BUILDINGTYPE as i32))
        {
            if (((*building).Adjacent) > (1)) {
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            TypedPtrList_BuildingClass_::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_59,
                                )),
                            )
                        }))
                    {
                        'for_body: {
                            let mut obj: *mut BuildingClass = (unsafe {
                                TypedPtrList_BuildingClass_::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Buildings_59,
                                    )),
                                    index,
                                )
                            });
                            if (((!((obj).is_null())) && (!((*obj).IsInLimbo)))
                                && (((*(*(*obj).House).Class).House as i32) == (house as i32)))
                                && ((*(*obj).Class).IsBase)
                            {
                                let mut centdist: i32 = (unsafe {
                                    Distance_52(
                                        (unsafe { ObjectClass::Center_Coord(&raw const (*obj)) }),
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
}
impl DisplayClass {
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
            let _object: *const ObjectTypeClass = (*this).PendingObject;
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
}
impl DisplayClass {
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
}
impl DisplayClass {
    pub unsafe fn Cursor_Mark(this: *mut Self, mut pos: i16, mut on: bool) {
        let mut ptr: *const i16 = std::ptr::null();
        let mut cellptr: *mut CellClass = std::ptr::null_mut();
        if ((pos as u32) >= (((128) * (128)) as u32)) {
            return;
        }
        ptr = (*this).CursorSize;
        'loop_: while (((*ptr) as i32) != (32767)) {
            let mut cell: i16 = (((pos as i32) + ((*ptr.postfix_inc()) as i32)) as i16);
            if (unsafe { MapClass::In_Radar(this, cell) }) {
                cellptr = (&mut (*(unsafe { MapClass::operator_index_26(&raw mut (*this), cell) }))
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
                if (unsafe { MapClass::In_Radar(this, cell) }) {
                    cellptr =
                        (&mut (*(unsafe { MapClass::operator_index_26(&raw mut (*this), cell) }))
                            as *mut CellClass);
                    (unsafe { CellClass::Redraw_Objects(&raw mut (*cellptr), false) });
                }
            }
        }
    }
}
impl DisplayClass {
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
        (unsafe { MapClass::AI(this, input, x, y) });
    }
}
impl DisplayClass {
    pub unsafe fn Submit(this: *mut Self, mut object: *const ObjectClass, mut layer: LayerType) {
        if !(object).is_null() {
            (unsafe {
                let _sort: bool = ((layer as i32) == (LayerType_LAYER_GROUND as i32));
                LayerClass::Submit(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Layer_104))
                        [(layer) as usize],
                    object,
                    _sort,
                )
            });
        }
    }
}
impl DisplayClass {
    pub unsafe fn Remove(this: *mut Self, mut object: *const ObjectClass, mut layer: LayerType) {
        ();
        ();
        if !(object).is_null() {
            (unsafe {
                LayerClass::Delete(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Layer_104))
                        [(layer) as usize],
                    (object as *mut ObjectClass),
                )
            });
        }
    }
}
impl DisplayClass {
    pub unsafe fn Click_Cell_Calc(this: *const Self, mut x: i32, mut y: i32) -> i16 {
        x -= (*this).TacPixelX;
        x = ((unsafe { Pixel_To_Lepton_45(x) }) as i32);
        y -= (*this).TacPixelY;
        y = ((unsafe { Pixel_To_Lepton_45(y) }) as i32);
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut IgnoreViewConstraints_123))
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
}
impl DisplayClass {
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
            (unsafe { MapClass::Flag_To_Redraw(this, false) });
            let mut index: i32 = 0_i32;
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    LayerClass::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Layer_104))
                            [(LayerType_LAYER_TOP) as usize],
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        ObjectClass::Mark(
                            &raw mut (*(unsafe {
                                LayerClass::operator_index(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Layer_104,
                                    ))[(LayerType_LAYER_TOP) as usize],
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
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Layer_104))
                            [(LayerType_LAYER_AIR) as usize],
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        ObjectClass::Mark(
                            &raw mut (*(unsafe {
                                LayerClass::operator_index(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Layer_104,
                                    ))[(LayerType_LAYER_AIR) as usize],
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
}
impl DisplayClass {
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
            if (unsafe { MapClass::In_Radar(this, newcell) }) {
                (unsafe {
                    CellClass::Redraw_Objects(
                        &raw mut (*(unsafe {
                            MapClass::operator_index_26(&raw mut (*this), newcell)
                        })),
                        false,
                    )
                });
            }
            count.postfix_inc();
        }
    }
}
impl DisplayClass {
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
            (&(*(unsafe { MapClass::operator_index_28(&raw const (*this), cell) }))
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
                && (unsafe { MapClass::In_Radar(this, cell) })
            {
                index |= 64;
            }
            cell.postfix_inc();
            cellptr.postfix_inc();
            if (!(unsafe { CellClass::Is_Mapped(&raw const (*cellptr), house) }))
                && (unsafe { MapClass::In_Radar(this, cell) })
            {
                index |= 128;
            }
            cell.postfix_inc();
            cellptr.postfix_inc();
            if (!(unsafe { CellClass::Is_Mapped(&raw const (*cellptr), house) }))
                && (unsafe { MapClass::In_Radar(this, cell) })
            {
                index |= 1;
            }
            cell = ((cell as i32) + ((128) - (2))) as i16;
            cellptr = (cellptr).wrapping_add((((128) - (2)) as i32) as usize);
            if (!(unsafe { CellClass::Is_Mapped(&raw const (*cellptr), house) }))
                && (unsafe { MapClass::In_Radar(this, cell) })
            {
                index |= 32;
            }
            cell = ((cell as i32) + 2) as i16;
            cellptr = (cellptr).wrapping_add((2 as i32) as usize);
            if (!(unsafe { CellClass::Is_Mapped(&raw const (*cellptr), house) }))
                && (unsafe { MapClass::In_Radar(this, cell) })
            {
                index |= 2;
            }
            cell = ((cell as i32) + ((128) - (2))) as i16;
            cellptr = (cellptr).wrapping_add((((128) - (2)) as i32) as usize);
            if (!(unsafe { CellClass::Is_Mapped(&raw const (*cellptr), house) }))
                && (unsafe { MapClass::In_Radar(this, cell) })
            {
                index |= 16;
            }
            cell.postfix_inc();
            cellptr.postfix_inc();
            if (!(unsafe { CellClass::Is_Mapped(&raw const (*cellptr), house) }))
                && (unsafe { MapClass::In_Radar(this, cell) })
            {
                index |= 8;
            }
            cell.postfix_inc();
            cellptr.postfix_inc();
            if (!(unsafe { CellClass::Is_Mapped(&raw const (*cellptr), house) }))
                && (unsafe { MapClass::In_Radar(this, cell) })
            {
                index |= 4;
            }
            value = ((*std::cell::LazyCell::force_mut(&mut *&raw mut _shadow_236))[(index) as usize]
                as i32);
        }
        return (value);
    }
}
static mut _shadow_236: std::cell::LazyCell<[libc::c_char; 256]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (-1_i32 as libc::c_char),
            (33 as libc::c_char),
            (2 as libc::c_char),
            (2 as libc::c_char),
            (34 as libc::c_char),
            (37 as libc::c_char),
            (2 as libc::c_char),
            (2 as libc::c_char),
            (4 as libc::c_char),
            (26 as libc::c_char),
            (6 as libc::c_char),
            (6 as libc::c_char),
            (4 as libc::c_char),
            (26 as libc::c_char),
            (6 as libc::c_char),
            (6 as libc::c_char),
            (35 as libc::c_char),
            (45 as libc::c_char),
            (17 as libc::c_char),
            (17 as libc::c_char),
            (38 as libc::c_char),
            (41 as libc::c_char),
            (17 as libc::c_char),
            (17 as libc::c_char),
            (4 as libc::c_char),
            (26 as libc::c_char),
            (6 as libc::c_char),
            (6 as libc::c_char),
            (4 as libc::c_char),
            (26 as libc::c_char),
            (6 as libc::c_char),
            (6 as libc::c_char),
            (8 as libc::c_char),
            (21 as libc::c_char),
            (10 as libc::c_char),
            (10 as libc::c_char),
            (27 as libc::c_char),
            (31 as libc::c_char),
            (10 as libc::c_char),
            (10 as libc::c_char),
            (12 as libc::c_char),
            (23 as libc::c_char),
            (14 as libc::c_char),
            (14 as libc::c_char),
            (12 as libc::c_char),
            (23 as libc::c_char),
            (14 as libc::c_char),
            (14 as libc::c_char),
            (8 as libc::c_char),
            (21 as libc::c_char),
            (10 as libc::c_char),
            (10 as libc::c_char),
            (27 as libc::c_char),
            (31 as libc::c_char),
            (10 as libc::c_char),
            (10 as libc::c_char),
            (12 as libc::c_char),
            (23 as libc::c_char),
            (14 as libc::c_char),
            (14 as libc::c_char),
            (12 as libc::c_char),
            (23 as libc::c_char),
            (14 as libc::c_char),
            (14 as libc::c_char),
            (32 as libc::c_char),
            (36 as libc::c_char),
            (25 as libc::c_char),
            (25 as libc::c_char),
            (44 as libc::c_char),
            (40 as libc::c_char),
            (25 as libc::c_char),
            (25 as libc::c_char),
            (19 as libc::c_char),
            (30 as libc::c_char),
            (20 as libc::c_char),
            (20 as libc::c_char),
            (19 as libc::c_char),
            (30 as libc::c_char),
            (20 as libc::c_char),
            (20 as libc::c_char),
            (39 as libc::c_char),
            (43 as libc::c_char),
            (29 as libc::c_char),
            (29 as libc::c_char),
            (42 as libc::c_char),
            (46 as libc::c_char),
            (29 as libc::c_char),
            (29 as libc::c_char),
            (19 as libc::c_char),
            (30 as libc::c_char),
            (20 as libc::c_char),
            (20 as libc::c_char),
            (19 as libc::c_char),
            (30 as libc::c_char),
            (20 as libc::c_char),
            (20 as libc::c_char),
            (8 as libc::c_char),
            (21 as libc::c_char),
            (10 as libc::c_char),
            (10 as libc::c_char),
            (27 as libc::c_char),
            (31 as libc::c_char),
            (10 as libc::c_char),
            (10 as libc::c_char),
            (12 as libc::c_char),
            (23 as libc::c_char),
            (14 as libc::c_char),
            (14 as libc::c_char),
            (12 as libc::c_char),
            (23 as libc::c_char),
            (14 as libc::c_char),
            (14 as libc::c_char),
            (8 as libc::c_char),
            (21 as libc::c_char),
            (10 as libc::c_char),
            (10 as libc::c_char),
            (27 as libc::c_char),
            (31 as libc::c_char),
            (10 as libc::c_char),
            (10 as libc::c_char),
            (12 as libc::c_char),
            (23 as libc::c_char),
            (14 as libc::c_char),
            (14 as libc::c_char),
            (12 as libc::c_char),
            (23 as libc::c_char),
            (14 as libc::c_char),
            (14 as libc::c_char),
            (1 as libc::c_char),
            (1 as libc::c_char),
            (3 as libc::c_char),
            (3 as libc::c_char),
            (16 as libc::c_char),
            (16 as libc::c_char),
            (3 as libc::c_char),
            (3 as libc::c_char),
            (5 as libc::c_char),
            (5 as libc::c_char),
            (7 as libc::c_char),
            (7 as libc::c_char),
            (5 as libc::c_char),
            (5 as libc::c_char),
            (7 as libc::c_char),
            (7 as libc::c_char),
            (24 as libc::c_char),
            (24 as libc::c_char),
            (18 as libc::c_char),
            (18 as libc::c_char),
            (28 as libc::c_char),
            (28 as libc::c_char),
            (18 as libc::c_char),
            (18 as libc::c_char),
            (5 as libc::c_char),
            (5 as libc::c_char),
            (7 as libc::c_char),
            (7 as libc::c_char),
            (5 as libc::c_char),
            (5 as libc::c_char),
            (7 as libc::c_char),
            (7 as libc::c_char),
            (9 as libc::c_char),
            (9 as libc::c_char),
            (11 as libc::c_char),
            (11 as libc::c_char),
            (22 as libc::c_char),
            (22 as libc::c_char),
            (11 as libc::c_char),
            (11 as libc::c_char),
            (13 as libc::c_char),
            (13 as libc::c_char),
            (-2_i32 as libc::c_char),
            (-2_i32 as libc::c_char),
            (13 as libc::c_char),
            (13 as libc::c_char),
            (-2_i32 as libc::c_char),
            (-2_i32 as libc::c_char),
            (9 as libc::c_char),
            (9 as libc::c_char),
            (11 as libc::c_char),
            (11 as libc::c_char),
            (22 as libc::c_char),
            (22 as libc::c_char),
            (11 as libc::c_char),
            (11 as libc::c_char),
            (13 as libc::c_char),
            (13 as libc::c_char),
            (-2_i32 as libc::c_char),
            (-2_i32 as libc::c_char),
            (13 as libc::c_char),
            (13 as libc::c_char),
            (-2_i32 as libc::c_char),
            (-2_i32 as libc::c_char),
            (1 as libc::c_char),
            (1 as libc::c_char),
            (3 as libc::c_char),
            (3 as libc::c_char),
            (16 as libc::c_char),
            (16 as libc::c_char),
            (3 as libc::c_char),
            (3 as libc::c_char),
            (5 as libc::c_char),
            (5 as libc::c_char),
            (7 as libc::c_char),
            (7 as libc::c_char),
            (5 as libc::c_char),
            (5 as libc::c_char),
            (7 as libc::c_char),
            (7 as libc::c_char),
            (24 as libc::c_char),
            (24 as libc::c_char),
            (18 as libc::c_char),
            (18 as libc::c_char),
            (28 as libc::c_char),
            (28 as libc::c_char),
            (18 as libc::c_char),
            (18 as libc::c_char),
            (5 as libc::c_char),
            (5 as libc::c_char),
            (7 as libc::c_char),
            (7 as libc::c_char),
            (5 as libc::c_char),
            (5 as libc::c_char),
            (7 as libc::c_char),
            (7 as libc::c_char),
            (9 as libc::c_char),
            (9 as libc::c_char),
            (11 as libc::c_char),
            (11 as libc::c_char),
            (22 as libc::c_char),
            (22 as libc::c_char),
            (11 as libc::c_char),
            (11 as libc::c_char),
            (13 as libc::c_char),
            (13 as libc::c_char),
            (-2_i32 as libc::c_char),
            (-2_i32 as libc::c_char),
            (13 as libc::c_char),
            (13 as libc::c_char),
            (-2_i32 as libc::c_char),
            (-2_i32 as libc::c_char),
            (9 as libc::c_char),
            (9 as libc::c_char),
            (11 as libc::c_char),
            (11 as libc::c_char),
            (22 as libc::c_char),
            (22 as libc::c_char),
            (11 as libc::c_char),
            (11 as libc::c_char),
            (13 as libc::c_char),
            (13 as libc::c_char),
            (-2_i32 as libc::c_char),
            (-2_i32 as libc::c_char),
            (13 as libc::c_char),
            (13 as libc::c_char),
            (-2_i32 as libc::c_char),
            (-2_i32 as libc::c_char),
        ]
    });
impl DisplayClass {
    pub unsafe fn Map_Cell(
        this: *mut Self,
        mut cell: i16,
        mut house: *mut HouseClass,
        mut check_radar_spied: bool,
        mut and_for_allies: bool,
    ) -> bool {
        if ((house).is_null()) || (!(unsafe { MapClass::In_Radar(this, cell) })) {
            return (false);
        }
        if !((*house).IsHuman) {
            if (!(*std::cell::LazyCell::force_mut(&mut *&raw mut ShareAllyVisibility_87)))
                || ((!(and_for_allies)) && (!(check_radar_spied)))
            {
                return false;
            }
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_91)).Type as i32)
            != (GameType_GAME_GLYPHX_MULTIPLAYER as i32))
        {
            if (!(house).is_null())
                && ((house) != (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_56)))
            {
                if ((((*house).RadarSpied)
                    & (((1)
                        << (((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_56)))
                            .Class)
                            .House) as i32)) as u32))
                    != 0)
                {
                    house = (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_56));
                }
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_91)).Type as i32)
                    == (GameType_GAME_NORMAL as i32))
                    && (unsafe {
                        HouseClass::Is_Ally_5(
                            &raw const (*(house).cast_const()),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_56)),
                        )
                    })
                {
                    house = (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_56));
                }
            }
        } else {
            if (!(house).is_null()) && (check_radar_spied) {
                {
                    let mut i: i32 = 0;
                    'loop_: while ((i)
                        < (unsafe {
                            PlayerList::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Session_91,
                                ))
                                .Players,
                            )
                        }))
                    {
                        'for_body: {
                            let mut player_ptr: *mut HouseClass = (unsafe {
                                HouseClass::As_Pointer(
                                    (*(unsafe {
                                        PlayerList::operator_index(
                                            &raw const (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Session_91,
                                            ))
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
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ShareAllyVisibility_87))
            && (and_for_allies))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_91)).Type as i32)
                == (GameType_GAME_GLYPHX_MULTIPLAYER as i32))
        {
            {
                let mut i: i32 = 0;
                'loop_: while ((i)
                    < (unsafe {
                        PlayerList::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_91))
                                .Players,
                        )
                    }))
                {
                    'for_body: {
                        let mut player_ptr: *mut HouseClass = (unsafe {
                            HouseClass::As_Pointer(
                                (*(unsafe {
                                    PlayerList::operator_index(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Session_91,
                                        ))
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
            (&mut (*(unsafe { MapClass::operator_index_26(&raw mut (*this), cell) }))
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
                        (&mut (*(unsafe { MapClass::operator_index_26(&raw mut (*this), c) }))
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
                &raw const (*(unsafe { MapClass::operator_index_26(&raw mut (*this), cell) })),
            )
        });
        if !(tech).is_null() {
            (unsafe { TechnoClass::Revealed(&raw mut (*tech), house) });
        }
        return (true);
    }
}
impl DisplayClass {
    pub unsafe fn Coord_To_Pixel(
        this: *const Self,
        mut coord: u32,
        x: *mut i32,
        y: *mut i32,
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
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut IgnoreViewConstraints_123))
                || (((xoff) <= (((*this).TacLeptonWidth as i32) + (((256) * (2)) * (2))))
                    && ((yoff) <= (((*this).TacLeptonHeight as i32) + (((256) * (2)) * (2)))))));
    }
}
impl DisplayClass {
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
}
impl DisplayClass {
    pub unsafe fn Cell_Object(
        this: *const Self,
        mut cell: i16,
        mut x: i32,
        mut y: i32,
    ) -> *mut ObjectClass {
        return (unsafe {
            CellClass::Cell_Object(
                &raw const (*(unsafe { MapClass::operator_index_28(&raw const (*this), cell) })),
                x,
                y,
            )
        });
    }
}
impl DisplayClass {
    pub unsafe fn Draw_It(this: *mut Self, mut forced: bool) {
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        (unsafe { MapClass::Draw_It(this, forced) });
        if ((*this).IsToRedraw != 0) || (forced) {
            (unsafe { BStart_167(BenchType_BENCH_TACTICAL) });
            (*this).IsToRedraw = (false as u32);
            (unsafe { DisplayClass::Refresh_Band(this) });
            (unsafe {
                ChronalVortexClass::Set_Redraw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ChronalVortex_95)),
                )
            });
            let mut num: i32 = (unsafe {
                MessageListClass::Num_Messages(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_91))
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
                                    MapClass::operator_index_26(&raw mut (*this), cell)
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
                                    MapClass::operator_index_26(&raw mut (*this), cell)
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
                                        MapClass::operator_index_26(&raw mut (*this), cell)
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
                                        MapClass::operator_index_26(&raw mut (*this), cell)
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
                                        MapClass::operator_index_26(&raw mut (*this), cell)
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
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_69)),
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
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut SeenBuff_68,
                                )),
                                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_69)),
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
                                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_69));
                            let _sx: i32 =
                                ((if ((oldx) < (0)) { -oldx } else { 0 }) + ((*this).TacPixelX));
                            let _sy: i32 =
                                ((if ((oldy) < (0)) { -oldy } else { 0 }) + ((*this).TacPixelY));
                            let _dx: i32 =
                                ((if ((oldx) < (0)) { 0 } else { oldx }) + ((*this).TacPixelX));
                            let _dy: i32 =
                                ((if ((oldy) < (0)) { 0 } else { oldy }) + ((*this).TacPixelY));
                            GraphicBufferClass::Blit_7(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut HidPage_69,
                                )),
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
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_86)).postfix_inc();
                (unsafe {
                    let _coord: u32 = (*this).DesiredTacticalCoord;
                    DisplayClass::Set_Tactical_Position(this, _coord)
                });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_86)).postfix_dec();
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
                                    'loop_: while ((x)
                                        <= ((unsafe {
                                            Lepton_To_Pixel_44((*this).TacLeptonWidth)
                                        }) + ((24) * (2))))
                                    {
                                        'for_body: {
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
                                                            MapClass::operator_index_26(
                                                                &raw mut (*this),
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
                                    'loop_: while ((x)
                                        <= ((unsafe {
                                            Lepton_To_Pixel_44((*this).TacLeptonWidth)
                                        }) + ((24) * (2))))
                                    {
                                        'for_body: {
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
                                                            MapClass::operator_index_26(
                                                                &raw mut (*this),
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
                                    'loop_: while ((y)
                                        <= ((unsafe {
                                            Lepton_To_Pixel_44((*this).TacLeptonHeight)
                                        }) + ((24) * (2))))
                                    {
                                        'for_body: {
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
                                                            MapClass::operator_index_26(
                                                                &raw mut (*this),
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
                                    'loop_: while ((y)
                                        <= ((unsafe {
                                            Lepton_To_Pixel_44((*this).TacLeptonHeight)
                                        }) + ((24) * (2))))
                                    {
                                        'for_body: {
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
                                                            MapClass::operator_index_26(
                                                                &raw mut (*this),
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
                                'loop_: while ((x)
                                    <= ((unsafe { Lepton_To_Pixel_44((*this).TacLeptonWidth) })
                                        + ((24) * (2))))
                                {
                                    'for_body: {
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
                                                            MapClass::operator_index_26(
                                                                &raw mut (*this),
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
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_86)).postfix_inc();
                if (((*this).DesiredTacticalCoord) != ((*this).TacticalCoord)) {
                    (unsafe {
                        let _coord: u32 = (*this).DesiredTacticalCoord;
                        DisplayClass::Set_Tactical_Position(this, _coord)
                    });
                }
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_86)).postfix_dec();
            }
            if forced {
                (unsafe {
                    BooleanVectorClass::Set(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CellRedraw_122)),
                    )
                });
            }
            if (unsafe {
                GraphicBufferClass::Lock(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_69)),
                )
            }) {
                (unsafe { DisplayClass::Redraw_Icons(this) });
                (unsafe {
                    GraphicBufferClass::Unlock(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_69)),
                    )
                });
            }
            if (unsafe {
                GraphicBufferClass::Lock(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_69)),
                )
            }) {
                (unsafe {
                    ChronalVortexClass::Render(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ChronalVortex_95)),
                    )
                });
                (unsafe { BStart_167(BenchType_BENCH_OBJECTS) });
                {
                    let mut layer: LayerType = LayerType_LAYER_FIRST;
                    'loop_: while ((layer as i32) < (LayerType_LAYER_COUNT as i32)) {
                        'for_body: {
                            {
                                let mut index: i32 = 0;
                                'loop_: while ((index)
                                    < (unsafe {
                                        LayerClass::Count(
                                            &raw const (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Layer_104,
                                            ))[(layer) as usize],
                                        )
                                    }))
                                {
                                    'for_body: {
                                        let mut ptr: *mut ObjectClass = (unsafe {
                                            LayerClass::operator_index(
                                                &raw const (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Layer_104,
                                                ))
                                                    [(layer) as usize],
                                                index,
                                            )
                                        });
                                        ();
                                        (unsafe { ObjectClass::Render(&raw mut (*ptr), forced) });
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
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_69)),
                )
            });
            if ((*this).IsRubberBand != 0) {
                (unsafe {
                    let _x1: i32 = (((*this).BandX) + ((*this).TacPixelX));
                    let _y1: i32 = (((*this).BandY) + ((*this).TacPixelY));
                    let _x2: i32 = (((*this).NewX) + ((*this).TacPixelX));
                    let _y2: i32 = (((*this).NewY) + ((*this).TacPixelY));
                    GraphicBufferClass::Draw_Rect(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_71))),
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
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CellRedraw_122)),
                )
            });
            (unsafe { BEnd_168(BenchType_BENCH_TACTICAL) });
        }
    }
}
impl DisplayClass {
    unsafe fn Redraw_Icons(this: *mut Self) {
        (*this).IsShadowPresent = (false as u32);
        {
            let mut y: i32 = -(unsafe { Coord_YLepton_41((*this).TacticalCoord) });
            'loop_: while ((y) <= ((*this).TacLeptonHeight as i32)) {
                'for_body: {
                    {
                        let mut x: i32 = -(unsafe { Coord_XLepton_40((*this).TacticalCoord) });
                        'loop_: while ((x) <= ((*this).TacLeptonWidth as i32)) {
                            'for_body: {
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
                                            MapClass::operator_index_25(&raw mut (*this), coord)
                                        }))
                                            as *mut CellClass);
                                        if (unsafe {
                                            CellClass::Is_Mapped(
                                                &raw const (*(cellptr).cast_const()),
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut PlayerPtr_56,
                                                )),
                                            )
                                        }) || (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Debug_Unshroud_84,
                                        )) {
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
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut PlayerPtr_56,
                                                )),
                                            )
                                        })) && (!(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Debug_Unshroud_84,
                                        ))) {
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
}
impl DisplayClass {
    unsafe fn Redraw_Shadow(this: *mut Self) {
        if ((*this).IsShadowPresent != 0) {
            {
                let mut y: i32 = -(unsafe { Coord_YLepton_41((*this).TacticalCoord) });
                'loop_: while ((y) <= ((*this).TacLeptonHeight as i32)) {
                    'for_body: {
                        {
                            let mut x: i32 = -(unsafe { Coord_XLepton_40((*this).TacticalCoord) });
                            'loop_: while ((x) <= ((*this).TacLeptonWidth as i32)) {
                                'for_body: {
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
                                                MapClass::operator_index_25(&raw mut (*this), coord)
                                            }))
                                                as *mut CellClass);
                                            if (unsafe {
                                                CellClass::Is_Visible(
                                                    &raw const (*(cellptr).cast_const()),
                                                    (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut PlayerPtr_56,
                                                    )),
                                                )
                                            }) {
                                                break 'for_body;
                                            }
                                            let mut shadow: i32 = -2_i32;
                                            if (unsafe {
                                                CellClass::Is_Mapped(
                                                    &raw const (*(cellptr).cast_const()),
                                                    (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut PlayerPtr_56,
                                                    )),
                                                )
                                            }) {
                                                shadow = (unsafe {
                                                    DisplayClass::Cell_Shadow(
                                                        (this).cast_const(),
                                                        cell,
                                                        (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut PlayerPtr_56,
                                                        )),
                                                    )
                                                });
                                            }
                                            if ((shadow) >= (0)) {
                                                (unsafe {
                                                    CC_Draw_Shape_175(
                                                        (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut ShadowShapes_120,
                                                        )),
                                                        shadow,
                                                        xpixel,
                                                        ypixel,
                                                        WindowNumberType_WINDOW_TACTICAL,
                                                        (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut SHAPE_GHOST_21,
                                                        )),
                                                        std::ptr::null(),
                                                        ((*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut ShadowTrans_121,
                                                        ))
                                                        .as_mut_ptr()
                                                            as *const ::libc::c_void),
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
                                                            GraphicBufferClass :: Fill_Rect ( &raw mut ( * (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_71)) ) , _x1 , _y1 , _x2 , _y2 , ( ColorType_BLACK as i32 ) , )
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
}
impl DisplayClass {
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
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Layer_104))
                            [(LayerType_LAYER_GROUND) as usize],
                    )
                }) as u32))
            {
                'for_body: {
                    let mut obj: *mut ObjectClass = (unsafe {
                        LayerClass::operator_index(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Layer_104))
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
}
impl DisplayClass {
    pub unsafe fn Prev_Object(this: *const Self, mut object: *mut ObjectClass) -> *mut ObjectClass {
        let mut firstobj: *mut ObjectClass = std::ptr::null_mut();
        let mut foundmatch: bool = false;
        if (object).is_null() {
            foundmatch = true;
        }
        {
            let mut uindex: i32 = ((unsafe {
                LayerClass::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Layer_104))
                        [(LayerType_LAYER_GROUND) as usize],
                )
            }) - (1));
            'loop_: while ((uindex) >= (0)) {
                'for_body: {
                    let mut obj: *mut ObjectClass = (unsafe {
                        LayerClass::operator_index(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Layer_104))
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
}
impl DisplayClass {
    pub unsafe fn Pixel_To_Coord(this: *const Self, mut x: i32, mut y: i32) -> u32 {
        x -= (*this).TacPixelX;
        x = ((unsafe { Pixel_To_Lepton_45(x) }) as i32);
        y -= (*this).TacPixelY;
        y = ((unsafe { Pixel_To_Lepton_45(y) }) as i32);
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut IgnoreViewConstraints_123))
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
}
impl DisplayClass {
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
            trycell = (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_82)).Waypoint
                [(waypoint) as usize];
        }
        if ((trycell as i32) == (-1_i32)) {
            trycell = cell;
        }
        if (zonecheck) && ((trycell as i32) != (-1_i32)) {
            zone = ((*(unsafe { MapClass::operator_index_28(&raw const (*this), trycell) })).Zones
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
}
impl DisplayClass {
    unsafe fn Good_Reinforcement_Cell(
        this: *const Self,
        mut outcell: i16,
        mut incell: i16,
        mut loco: SpeedType,
        mut zone: i32,
        mut mzone: MZoneType,
    ) -> bool {
        if !(unsafe {
            CellClass::Is_Clear_To_Move(
                &raw const (*(unsafe { MapClass::operator_index_28(&raw const (*this), outcell) })),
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
                &raw const (*(unsafe { MapClass::operator_index_28(&raw const (*this), incell) })),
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
                &raw const (*(unsafe { MapClass::operator_index_28(&raw const (*this), outcell) })),
            )
        })
        .is_null())
        {
            return (false);
        }
        if !((unsafe {
            CellClass::Cell_Techno(
                &raw const (*(unsafe { MapClass::operator_index_28(&raw const (*this), incell) })),
            )
        })
        .is_null())
        {
            return (false);
        }
        return (true);
    }
}
pub unsafe fn should_exclude_from_selection_237(mut obj: *mut ObjectClass) -> bool {
    return (((unsafe { ObjectClass::What_Am_I(&raw const (*(obj).cast_const())) }) as i32)
        == (RTTIType_RTTI_UNIT as i32))
        && (((*(*(obj as *mut UnitClass)).Class).IsToHarvest)
            || (unsafe {
                UnitClass::operator_eq(&raw const (*(obj as *mut UnitClass)), UnitType_UNIT_MCV)
            }));
}
impl DisplayClass {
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_64)) = true;
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    LayerClass::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Layer_104))
                            [(LayerType_LAYER_GROUND) as usize],
                    )
                }))
            {
                'for_body: {
                    let mut obj: *mut ObjectClass = (unsafe {
                        LayerClass::operator_index(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Layer_104))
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
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_56)),
                            )
                        }))))
                        && ((x) >= (x1)))
                        && ((x) <= (x2)))
                        && ((y) >= (y1)))
                        && ((y) <= (y2))
                    {
                        let mut old_allow_voice: bool =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_64));
                        let mut is_player_controlled: bool =
                            (!((hptr).is_null())) && ((*hptr).IsPlayerControl);
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_64)) =
                            (((*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_64))
                                as i32)
                                & (is_player_controlled as i32))
                                != 0;
                        if (unsafe { ObjectClass::Select(&raw mut (*obj), true) }) {
                            if is_player_controlled {
                                old_allow_voice = false;
                            }
                        }
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_64)) =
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
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_61)),
                    )
                }))
            {
                'for_body: {
                    let mut aircraft: *mut AircraftClass = (unsafe {
                        TypedPtrList_AircraftClass_::Ptr(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Aircraft_61,
                            )),
                            air_index,
                        )
                    });
                    let mut ocoord: u32 =
                        (unsafe { ObjectClass::Center_Coord(&raw const (*aircraft)) });
                    let mut x: i32 = ((unsafe { Coord_X_31(ocoord) }) as i32);
                    let mut y: i32 = ((unsafe { Coord_Y_32(ocoord) }) as i32);
                    if (((((((*(*aircraft).Class).IsSelectable)
                        && (!(unsafe {
                            TechnoClass::Is_Cloaked_2(
                                &raw const (*aircraft),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_56)),
                            )
                        })))
                        && (!(unsafe {
                            ObjectClass::Is_Selected_By_Player(&raw const (*aircraft))
                        })))
                        && ((x) >= (x1)))
                        && ((x) <= (x2)))
                        && ((y) >= (y1)))
                        && ((y) <= (y2))
                    {
                        let mut old_allow_voice: bool =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_64));
                        let mut is_player_controlled: bool = (*(*aircraft).House).IsPlayerControl;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_64)) =
                            (((*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_64))
                                as i32)
                                & (is_player_controlled as i32))
                                != 0;
                        if (unsafe { ObjectClass::Select(&raw mut (*aircraft), true) }) {
                            if is_player_controlled {
                                old_allow_voice = false;
                            }
                        }
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_64)) =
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
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentObject_63,
                        )),
                    )
                }))
                && ((!(player_controlled_units)) || (!(non_player_controlled_units)))
            {
                'for_body: {
                    let mut hptr: *mut HouseClass = (unsafe {
                        HouseClass::As_Pointer(
                            (unsafe {
                                ObjectClass :: Owner ( &raw const ( * ( ( * ( unsafe { DynamicVectorArrayClass_ObjectClass_ptr__20__0_ :: operator_index_5 ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_63)) , ( i as u32 ) , ) } ) ) ) .cast_const() ) , )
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
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_63,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut hptr: *mut HouseClass = (unsafe {
                            HouseClass::As_Pointer(
                                (unsafe {
                                    ObjectClass :: Owner ( &raw const ( * ( ( * ( unsafe { DynamicVectorArrayClass_ObjectClass_ptr__20__0_ :: operator_index_5 ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_63)) , ( i as u32 ) , ) } ) ) ) .cast_const() ) , )
                                }),
                            )
                        });
                        if !((*hptr).IsPlayerControl) {
                            let mut count_before: i32 = (unsafe {
                                DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_63,
                                    )),
                                )
                            });
                            (unsafe {
                                ObjectClass::Unselect(
                                    &raw mut (*(*(unsafe {
                                        DynamicVectorArrayClass_ObjectClass_ptr__20__0_ :: operator_index_5 ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_63)) , ( i as u32 ) , )
                                    }))),
                                )
                            });
                            if ((count_before)
                                <= (unsafe {
                                    DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CurrentObject_63,
                                        )),
                                    )
                                }))
                            {
                                (unsafe {
                                    GlyphX_Debug_Print_170(
                                        c"Select_These failed to remove an object".as_ptr(),
                                    )
                                });
                                (unsafe {
                                    let _object: *const *mut ObjectClass = &(*(unsafe {
                                        DynamicVectorArrayClass_ObjectClass_ptr__20__0_ :: operator_index_5 ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_63)) , ( i as u32 ) , )
                                    }));
                                    DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Delete_9(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CurrentObject_63,
                                        )),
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
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_63,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut exclude: bool = (unsafe {
                            should_exclude_from_selection_237(
                                (*(unsafe {
                                    DynamicVectorArrayClass_ObjectClass_ptr__20__0_ :: operator_index_5 ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_63)) , ( i as u32 ) , )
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
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_63,
                                )),
                            )
                        }))
                    {
                        'for_body: {
                            if (unsafe {
                                should_exclude_from_selection_237(
                                    (*(unsafe {
                                        DynamicVectorArrayClass_ObjectClass_ptr__20__0_ :: operator_index_5 ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_63)) , ( i as u32 ) , )
                                    })),
                                )
                            }) {
                                let mut count_before: i32 = (unsafe {
                                    DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CurrentObject_63,
                                        )),
                                    )
                                });
                                (unsafe {
                                    ObjectClass::Unselect(
                                        &raw mut (*(*(unsafe {
                                            DynamicVectorArrayClass_ObjectClass_ptr__20__0_ :: operator_index_5 ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_63)) , ( i as u32 ) , )
                                        }))),
                                    )
                                });
                                if ((count_before)
                                    <= (unsafe {
                                        DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                                            &raw const (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut CurrentObject_63,
                                            )),
                                        )
                                    }))
                                {
                                    (unsafe {
                                        GlyphX_Debug_Print_170(
                                            c"Select_These failed to remove an object".as_ptr(),
                                        )
                                    });
                                    (unsafe {
                                        let _object: *const *mut ObjectClass = &(*(unsafe {
                                            DynamicVectorArrayClass_ObjectClass_ptr__20__0_ :: operator_index_5 ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_63)) , ( i as u32 ) , )
                                        }));
                                        DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Delete_9(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut CurrentObject_63,
                                            )),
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_64)) = true;
    }
}
impl DisplayClass {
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
                                        MapClass::operator_index_26(&raw mut (*this), cell)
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
                                        MapClass::operator_index_26(&raw mut (*this), cell)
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
                                        MapClass::operator_index_26(&raw mut (*this), cell)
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
                                        MapClass::operator_index_26(&raw mut (*this), cell)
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
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Layer_104))
                            [(LayerType_LAYER_TOP) as usize],
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        ObjectClass::Mark(
                            &raw mut (*(unsafe {
                                LayerClass::operator_index(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Layer_104,
                                    ))[(LayerType_LAYER_TOP) as usize],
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
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Layer_104))
                            [(LayerType_LAYER_AIR) as usize],
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        ObjectClass::Mark(
                            &raw mut (*(unsafe {
                                LayerClass::operator_index(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Layer_104,
                                    ))[(LayerType_LAYER_AIR) as usize],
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
impl DisplayClass_TacticalClass {
    unsafe fn Action(this: *mut Self, mut flags: u32, key: *mut KeyNumType) -> i32 {
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        let mut shadow: bool = false;
        let mut object: *mut ObjectClass = std::ptr::null_mut();
        let mut action: ActionType = ActionType_ACTION_NONE;
        if (((flags)
            & (((((*std::cell::LazyCell::force_mut(&mut *&raw mut LEFTPRESS_8))
                | (*std::cell::LazyCell::force_mut(&mut *&raw mut LEFTRELEASE_10)))
                | (*std::cell::LazyCell::force_mut(&mut *&raw mut RIGHTPRESS_12)))
                | (*std::cell::LazyCell::force_mut(&mut *&raw mut RIGHTRELEASE_14)))
                as u32))
            != 0)
        {
            x = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_96))).MouseQX;
            y = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_96))).MouseQY;
        } else {
            x = (unsafe { Get_Mouse_X_163() });
            y = (unsafe { Get_Mouse_Y_164() });
        }
        let mut edge: bool = (((((y) == (0)) || ((x) == (0)))
            || ((x)
                == ((unsafe {
                    GraphicBufferClass::Get_Width(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_68)),
                    )
                }) - (1))))
            || ((y)
                == ((unsafe {
                    GraphicBufferClass::Get_Height(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_68)),
                    )
                }) - (1))));
        let mut coord: u32 = (unsafe {
            DisplayClass::Pixel_To_Coord(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)),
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
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)),
                                cell,
                            )
                        })),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_56)),
                    )
                })) && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Unshroud_84))));
            x -= (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)).TacPixelX;
            y -= (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)).TacPixelY;
            if ((cell as i32)
                != ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)).ZoneCell as i32))
            {
                (unsafe {
                    DisplayClass::Set_Cursor_Pos(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)),
                        cell,
                    )
                });
            }
            if !(shadow) {
                object = (unsafe {
                    MapClass::Close_Object(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)),
                        coord,
                    )
                });
                if ((!((object).is_null()))
                    && (unsafe { ObjectClass::Is_Techno(&raw const (*(object).cast_const())) }))
                    && (unsafe {
                        TechnoClass::Is_Cloaked_3(
                            &raw const (*(object as *mut TechnoClass).cast_const()),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_56)),
                            true,
                        )
                    })
                {
                    object = std::ptr::null_mut();
                }
            }
            if ((unsafe {
                DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_63)),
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
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)).IsRepairMode != 0) {
                    if ((!(object).is_null())
                        && (((unsafe { ObjectClass::Owner(&raw const (*(object).cast_const())) })
                            as i32)
                            == ((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_56)))
                                .Class)
                                .House as i32)))
                        && (unsafe { ObjectClass::Can_Repair(&raw const (*(object).cast_const())) })
                    {
                        action = ActionType_ACTION_REPAIR;
                    } else {
                        action = ActionType_ACTION_NO_REPAIR;
                    }
                }
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)).IsSellMode != 0) {
                    if ((!(object).is_null())
                        && (((unsafe { ObjectClass::Owner(&raw const (*(object).cast_const())) })
                            as i32)
                            == ((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_56)))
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
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)),
                                cell,
                            )
                        }))
                        .Overlay as i32)
                            != (OverlayType_OVERLAY_NONE as i32))
                            && ((*(unsafe {
                                OverlayTypeClass::As_Reference(
                                    (*(unsafe {
                                        MapClass::operator_index_26(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_124,
                                            )),
                                            cell,
                                        )
                                    }))
                                    .Overlay,
                                )
                            }))
                            .IsWall))
                            && (((*(unsafe {
                                MapClass::operator_index_26(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_124,
                                    )),
                                    cell,
                                )
                            }))
                            .Owner as i32)
                                == ((*(*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PlayerPtr_56,
                                )))
                                .Class)
                                    .House as i32))
                        {
                            action = ActionType_ACTION_SELL;
                        } else {
                            action = ActionType_ACTION_NO_SELL;
                        }
                    }
                }
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)).IsTargettingMode
                    as i32)
                    == (SpecialWeaponType_SPC_NUCLEAR_BOMB as i32))
                {
                    action = ActionType_ACTION_NUKE_BOMB;
                }
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)).IsTargettingMode
                    as i32)
                    == (SpecialWeaponType_SPC_PARA_BOMB as i32))
                {
                    action = ActionType_ACTION_PARA_BOMB;
                }
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)).IsTargettingMode
                    as i32)
                    == (SpecialWeaponType_SPC_PARA_INFANTRY as i32))
                {
                    action = ActionType_ACTION_PARA_INFANTRY;
                }
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)).IsTargettingMode
                    as i32)
                    == (SpecialWeaponType_SPC_SPY_MISSION as i32))
                {
                    action = ActionType_ACTION_SPY_MISSION;
                }
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)).IsTargettingMode
                    as i32)
                    == (SpecialWeaponType_SPC_IRON_CURTAIN as i32))
                {
                    action = ActionType_ACTION_IRON_CURTAIN;
                }
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)).IsTargettingMode
                    as i32)
                    == (SpecialWeaponType_SPC_CHRONOSPHERE as i32))
                {
                    action = ActionType_ACTION_CHRONOSPHERE;
                }
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)).IsTargettingMode
                    as i32)
                    == ((SpecialWeaponType_SPC_COUNT) as i32))
                {
                    action = ActionType_ACTION_CHRONO2;
                    if shadow {
                        action = ActionType_ACTION_NOMOVE;
                    }
                    let mut tobject: *const ObjectClass = (unsafe {
                        As_Object_177(
                            (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_56)))
                                .UnitToTeleport,
                        )
                    })
                    .cast_const();
                    if (!((tobject).is_null()))
                        && (unsafe { ObjectClass::Is_Techno(&raw const (*tobject)) })
                    {
                        let mut uobject: *const TechnoClass = (tobject as *const TechnoClass);
                        if !(unsafe { TechnoClass::Can_Teleport_Here(&raw const (*uobject), cell) })
                        {
                            action = ActionType_ACTION_NOMOVE;
                        }
                    } else {
                        action = ActionType_ACTION_NOMOVE;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124))
                            .IsTargettingMode = SpecialWeaponType_SPC_NONE;
                    }
                }
                if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)).PendingObject)
                    .is_null()
                {
                    action = ActionType_ACTION_NONE;
                }
            }
            if ((cell as i32)
                != ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)).ZoneCell as i32))
            {
                (unsafe {
                    DisplayClass::Set_Cursor_Pos(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)),
                        cell,
                    )
                });
            }
            if (((flags)
                & ((*std::cell::LazyCell::force_mut(&mut *&raw mut RIGHTPRESS_12)) as u32))
                != 0)
            {
                (unsafe {
                    DisplayClass::Mouse_Right_Press(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)),
                    )
                });
            }
            if (((flags) & ((*std::cell::LazyCell::force_mut(&mut *&raw mut LEFTUP_11)) as u32))
                != 0)
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)).IsRubberBand != 0)
            {
                flags |= ((*std::cell::LazyCell::force_mut(&mut *&raw mut LEFTRELEASE_10)) as u32);
            }
            if !(edge) {
                if (((flags)
                    & ((*std::cell::LazyCell::force_mut(&mut *&raw mut LEFTUP_11)) as u32))
                    != 0)
                {
                    (unsafe {
                        DisplayClass::Mouse_Left_Up(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)),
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
                & ((*std::cell::LazyCell::force_mut(&mut *&raw mut LEFTRELEASE_10)) as u32))
                != 0)
            {
                (unsafe {
                    DisplayClass::Mouse_Left_Release(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)),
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
                    & ((*std::cell::LazyCell::force_mut(&mut *&raw mut LEFTPRESS_8)) as u32))
                    != 0)
            {
                (unsafe {
                    DisplayClass::Mouse_Left_Up(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)),
                        cell,
                        shadow,
                        object,
                        action,
                        false,
                    )
                });
                (unsafe {
                    DisplayClass::Mouse_Left_Press(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)),
                        x,
                        y,
                    )
                });
            }
            if (((flags) & ((*std::cell::LazyCell::force_mut(&mut *&raw mut LEFTHELD_9)) as u32))
                != 0)
            {
                (unsafe {
                    DisplayClass::Mouse_Left_Held(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)),
                        x,
                        y,
                    )
                });
            }
        }
        return (unsafe { GadgetClass::Action(this, 0_u32, key) });
    }
}
impl DisplayClass_TacticalClass {
    pub unsafe fn Selection_At_Mouse(this: *mut Self, mut flags: u32, key: *mut KeyNumType) -> i32 {
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        let mut edge: bool = false;
        if (((flags)
            & (((((*std::cell::LazyCell::force_mut(&mut *&raw mut LEFTPRESS_8))
                | (*std::cell::LazyCell::force_mut(&mut *&raw mut LEFTRELEASE_10)))
                | (*std::cell::LazyCell::force_mut(&mut *&raw mut RIGHTPRESS_12)))
                | (*std::cell::LazyCell::force_mut(&mut *&raw mut RIGHTRELEASE_14)))
                as u32))
            != 0)
        {
            x = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_96))).MouseQX;
            y = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_96))).MouseQY;
        } else {
            x = (unsafe { Get_Mouse_X_163() });
            y = (unsafe { Get_Mouse_Y_164() });
            if (((x) == (0)) || ((y) == (199))) || ((x) == (319)) {
                edge = true;
            }
        }
        let mut coord: u32 = (unsafe {
            DisplayClass::Pixel_To_Coord(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)),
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
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)),
                                cell,
                            )
                        })),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_56)),
                    )
                })) && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Unshroud_84))));
            x -= (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)).TacPixelX;
            y -= (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)).TacPixelY;
            if ((cell as i32)
                != ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)).ZoneCell as i32))
            {
                (unsafe {
                    DisplayClass::Set_Cursor_Pos(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)),
                        cell,
                    )
                });
            }
            let mut object: *mut ObjectClass = std::ptr::null_mut();
            if !(shadow) {
                object = (unsafe {
                    MapClass::Close_Object(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)),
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
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)),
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
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)),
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
}
impl DisplayClass_TacticalClass {
    pub unsafe fn Command_Object(this: *mut Self, mut flags: u32, key: *mut KeyNumType) -> i32 {
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        let mut edge: bool = false;
        if (((flags)
            & (((((*std::cell::LazyCell::force_mut(&mut *&raw mut LEFTPRESS_8))
                | (*std::cell::LazyCell::force_mut(&mut *&raw mut LEFTRELEASE_10)))
                | (*std::cell::LazyCell::force_mut(&mut *&raw mut RIGHTPRESS_12)))
                | (*std::cell::LazyCell::force_mut(&mut *&raw mut RIGHTRELEASE_14)))
                as u32))
            != 0)
        {
            x = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_96))).MouseQX;
            y = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_96))).MouseQY;
        } else {
            x = (unsafe { Get_Mouse_X_163() });
            y = (unsafe { Get_Mouse_Y_164() });
            if (((x) == (0)) || ((y) == (199))) || ((x) == (319)) {
                edge = true;
            }
        }
        let mut coord: u32 = (unsafe {
            DisplayClass::Pixel_To_Coord(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)),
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
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)),
                                cell,
                            )
                        })),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_56)),
                    )
                })) && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Unshroud_84))));
            x -= (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)).TacPixelX;
            y -= (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)).TacPixelY;
            if ((cell as i32)
                != ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)).ZoneCell as i32))
            {
                (unsafe {
                    DisplayClass::Set_Cursor_Pos(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)),
                        cell,
                    )
                });
            }
            let mut object: *mut ObjectClass = std::ptr::null_mut();
            if !(shadow) {
                object = (unsafe {
                    MapClass::Close_Object(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)),
                        coord,
                    )
                });
            }
            if ((unsafe {
                DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_63)),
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
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)),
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
impl DisplayClass {
    unsafe fn Mouse_Right_Press(this: *mut Self) {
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
            MapClass::Set_Default_Mouse(
                this,
                MouseType_MOUSE_NORMAL,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)).IsSmall,
            )
        });
    }
}
impl DisplayClass {
    unsafe fn Mouse_Left_Up(
        this: *mut Self,
        mut cell: i16,
        mut shadow: bool,
        mut object: *mut ObjectClass,
        mut action: ActionType,
        mut wsmall: bool,
    ) {
        (*this).IsTentative = (false as u32);
        let mut target: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut TARGET_NONE_54));
        if !((object).is_null()) {
            target = (unsafe { ObjectClass::As_Target(&raw const (*(object).cast_const())) });
        } else {
            if ((cell as i32) != (-1_i32)) {
                target = (unsafe { As_Target_172(cell) });
            }
        }
        if shadow {
            switch!(match (action as i32) {
                __v if __v == (ActionType_ACTION_NO_DEPLOY as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this, MouseType_MOUSE_NO_DEPLOY, wsmall)
                    });
                    break;
                }
                __v if __v == (ActionType_ACTION_NO_ENTER as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this, MouseType_MOUSE_NO_ENTER, wsmall)
                    });
                    break;
                }
                __v if __v == (ActionType_ACTION_NO_GREPAIR as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this, MouseType_MOUSE_NO_GREPAIR, wsmall)
                    });
                    break;
                }
                __v if __v == (ActionType_ACTION_DAMAGE as i32) => {
                    (unsafe { MapClass::Set_Default_Mouse(this, MouseType_MOUSE_NORMAL, wsmall) });
                    break;
                }
                __v if __v == (ActionType_ACTION_GREPAIR as i32) => {
                    (unsafe { MapClass::Set_Default_Mouse(this, MouseType_MOUSE_NORMAL, wsmall) });
                    break;
                }
                __v if __v == (ActionType_ACTION_GUARD_AREA as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this, MouseType_MOUSE_AREA_GUARD, wsmall)
                    });
                    break;
                }
                __v if __v == (ActionType_ACTION_NONE as i32) => {
                    (unsafe { MapClass::Set_Default_Mouse(this, MouseType_MOUSE_NORMAL, wsmall) });
                    break;
                }
                __v if __v == (ActionType_ACTION_NO_SELL as i32)
                    || __v == (ActionType_ACTION_SELL as i32)
                    || __v == (ActionType_ACTION_SELL_UNIT as i32) =>
                {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this, MouseType_MOUSE_NO_SELL_BACK, wsmall)
                    });
                    break;
                }
                __v if __v == (ActionType_ACTION_NO_REPAIR as i32)
                    || __v == (ActionType_ACTION_REPAIR as i32) =>
                {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this, MouseType_MOUSE_NO_REPAIR, wsmall)
                    });
                    break;
                }
                __v if __v == (ActionType_ACTION_NUKE_BOMB as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this, MouseType_MOUSE_NUCLEAR_BOMB, wsmall)
                    });
                    break;
                }
                __v if __v == (ActionType_ACTION_AIR_STRIKE as i32)
                    || __v == (ActionType_ACTION_PARA_BOMB as i32)
                    || __v == (ActionType_ACTION_PARA_INFANTRY as i32)
                    || __v == (ActionType_ACTION_SPY_MISSION as i32)
                    || __v == (ActionType_ACTION_IRON_CURTAIN as i32) =>
                {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this, MouseType_MOUSE_AIR_STRIKE, wsmall)
                    });
                    break;
                }
                __v if __v == (ActionType_ACTION_CHRONOSPHERE as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this, MouseType_MOUSE_CHRONO_SELECT, wsmall)
                    });
                    break;
                }
                __v if __v == (ActionType_ACTION_CHRONO2 as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this, MouseType_MOUSE_CHRONO_DEST, wsmall)
                    });
                    break;
                }
                __v if __v == (ActionType_ACTION_HEAL as i32) => {
                    (unsafe { MapClass::Set_Default_Mouse(this, MouseType_MOUSE_HEAL, wsmall) });
                    break;
                }
                __v if __v == (ActionType_ACTION_NOMOVE as i32) => {
                    if ((unsafe {
                        DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_63,
                            )),
                        )
                    }) != 0)
                    {
                        let mut mouse_type: MouseType = MouseType_MOUSE_NO_MOVE;
                        {
                            let mut i: i32 = 0;
                            'loop_: while ((i)
                                < (unsafe {
                                    DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CurrentObject_63,
                                        )),
                                    )
                                }))
                            {
                                'for_body: {
                                    if (((unsafe {
                                        ObjectClass :: What_Am_I ( &raw const ( * ( ( * ( unsafe { DynamicVectorArrayClass_ObjectClass_ptr__20__0_ :: operator_index_5 ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_63)) , ( i as u32 ) , ) } ) ) ) .cast_const() ) , )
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
                        (unsafe { MapClass::Set_Default_Mouse(this, mouse_type, wsmall) });
                        break;
                    }
                }
                _ => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this, MouseType_MOUSE_CAN_MOVE, wsmall)
                    });
                    break;
                }
            });
        } else {
            switch!(match (action as i32) {
                __v if __v == (ActionType_ACTION_NO_DEPLOY as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this, MouseType_MOUSE_NO_DEPLOY, wsmall)
                    });
                    break;
                }
                __v if __v == (ActionType_ACTION_NO_ENTER as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this, MouseType_MOUSE_NO_ENTER, wsmall)
                    });
                    break;
                }
                __v if __v == (ActionType_ACTION_NO_GREPAIR as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this, MouseType_MOUSE_NO_GREPAIR, wsmall)
                    });
                    break;
                }
                __v if __v == (ActionType_ACTION_DAMAGE as i32) => {
                    (unsafe { MapClass::Set_Default_Mouse(this, MouseType_MOUSE_DAMAGE, wsmall) });
                    break;
                }
                __v if __v == (ActionType_ACTION_GREPAIR as i32) => {
                    (unsafe { MapClass::Set_Default_Mouse(this, MouseType_MOUSE_GREPAIR, wsmall) });
                    break;
                }
                __v if __v == (ActionType_ACTION_TOGGLE_SELECT as i32)
                    || __v == (ActionType_ACTION_SELECT as i32) =>
                {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this, MouseType_MOUSE_CAN_SELECT, wsmall)
                    });
                    break;
                }
                __v if __v == (ActionType_ACTION_MOVE as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this, MouseType_MOUSE_CAN_MOVE, wsmall)
                    });
                    break;
                }
                __v if __v == (ActionType_ACTION_GUARD_AREA as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this, MouseType_MOUSE_AREA_GUARD, wsmall)
                    });
                    break;
                }
                __v if __v == (ActionType_ACTION_ATTACK as i32) => {
                    if (((unsafe { Target_Legal_173(target) })
                        && ((unsafe {
                            DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_63,
                                )),
                            )
                        }) == (1)))
                        && (unsafe {
                            ObjectClass :: Is_Techno ( &raw const ( * ( ( * ( unsafe { DynamicVectorArrayClass_ObjectClass_ptr__20__0_ :: operator_index_5 ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_63)) , 0_u32 , ) } ) ) ) .cast_const() ) , )
                        }))
                        && (unsafe {
                            TechnoClass :: In_Range ( &raw const ( * ( ( ( ( * ( unsafe { DynamicVectorArrayClass_ObjectClass_ptr__20__0_ :: operator_index_5 ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_63)) , 0_u32 , ) } ) ) as *mut TechnoClass ) ) ) .cast_const() ) , target , 0 , )
                        })
                    {
                        (unsafe {
                            MapClass::Set_Default_Mouse(this, MouseType_MOUSE_STAY_ATTACK, wsmall)
                        });
                        break;
                    }
                }
                __v if __v == (ActionType_ACTION_HARVEST as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this, MouseType_MOUSE_CAN_ATTACK, wsmall)
                    });
                    break;
                }
                __v if __v == (ActionType_ACTION_SABOTAGE as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this, MouseType_MOUSE_DEMOLITIONS, wsmall)
                    });
                    break;
                }
                __v if __v == (ActionType_ACTION_ENTER as i32)
                    || __v == (ActionType_ACTION_CAPTURE as i32) =>
                {
                    (unsafe { MapClass::Set_Default_Mouse(this, MouseType_MOUSE_ENTER, wsmall) });
                    break;
                }
                __v if __v == (ActionType_ACTION_NOMOVE as i32) => {
                    (unsafe { MapClass::Set_Default_Mouse(this, MouseType_MOUSE_NO_MOVE, wsmall) });
                    break;
                }
                __v if __v == (ActionType_ACTION_NO_SELL as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this, MouseType_MOUSE_NO_SELL_BACK, wsmall)
                    });
                    break;
                }
                __v if __v == (ActionType_ACTION_NO_REPAIR as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this, MouseType_MOUSE_NO_REPAIR, wsmall)
                    });
                    break;
                }
                __v if __v == (ActionType_ACTION_SELF as i32) => {
                    (unsafe { MapClass::Set_Default_Mouse(this, MouseType_MOUSE_DEPLOY, wsmall) });
                    break;
                }
                __v if __v == (ActionType_ACTION_REPAIR as i32) => {
                    (unsafe { MapClass::Set_Default_Mouse(this, MouseType_MOUSE_REPAIR, wsmall) });
                    break;
                }
                __v if __v == (ActionType_ACTION_SELL_UNIT as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this, MouseType_MOUSE_SELL_UNIT, wsmall)
                    });
                    break;
                }
                __v if __v == (ActionType_ACTION_SELL as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this, MouseType_MOUSE_SELL_BACK, wsmall)
                    });
                    break;
                }
                __v if __v == (ActionType_ACTION_NUKE_BOMB as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this, MouseType_MOUSE_NUCLEAR_BOMB, wsmall)
                    });
                    break;
                }
                __v if __v == (ActionType_ACTION_AIR_STRIKE as i32)
                    || __v == (ActionType_ACTION_PARA_BOMB as i32)
                    || __v == (ActionType_ACTION_PARA_INFANTRY as i32)
                    || __v == (ActionType_ACTION_SPY_MISSION as i32)
                    || __v == (ActionType_ACTION_IRON_CURTAIN as i32) =>
                {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this, MouseType_MOUSE_AIR_STRIKE, wsmall)
                    });
                    break;
                }
                __v if __v == (ActionType_ACTION_CHRONOSPHERE as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this, MouseType_MOUSE_CHRONO_SELECT, wsmall)
                    });
                    break;
                }
                __v if __v == (ActionType_ACTION_CHRONO2 as i32) => {
                    (unsafe {
                        MapClass::Set_Default_Mouse(this, MouseType_MOUSE_CHRONO_DEST, wsmall)
                    });
                    break;
                }
                __v if __v == (ActionType_ACTION_HEAL as i32) => {
                    (unsafe { MapClass::Set_Default_Mouse(this, MouseType_MOUSE_HEAL, wsmall) });
                    break;
                }
                __v if __v == (ActionType_ACTION_TOGGLE_PRIMARY as i32) => {
                    (unsafe { MapClass::Set_Default_Mouse(this, MouseType_MOUSE_DEPLOY, wsmall) });
                    break;
                }
                _ => {
                    (unsafe { MapClass::Set_Default_Mouse(this, MouseType_MOUSE_NORMAL, wsmall) });
                    break;
                }
            });
        }
    }
}
impl DisplayClass {
    unsafe fn Mouse_Left_Release(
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
                    let mut _ev: EventClass = <EventClass>::zero_init();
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
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_94)),
                        &mut _ev,
                    )
                });
            } else {
                (unsafe {
                    Speak_169((*std::cell::LazyCell::force_mut(&mut *&raw mut VOX_DEPLOY_22)))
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
                (unsafe { MapClass::Set_Default_Mouse(this, MouseType_MOUSE_NORMAL, wsmall) });
                (*this).IsRubberBand = (false as u32);
                (*this).IsTentative = (false as u32);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)).IsToRedraw =
                    (true as u32);
                (unsafe {
                    MapClass::Flag_To_Redraw(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)),
                        false,
                    )
                });
            } else {
                if ((action as i32) == (ActionType_ACTION_TOGGLE_SELECT as i32)) {
                    if (!(!(object).is_null()))
                        || (!((unsafe {
                            DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_63,
                                )),
                            )
                        }) != 0))
                    {
                        action = ActionType_ACTION_SELECT;
                    } else {
                        if (unsafe {
                            ObjectClass::Is_Selected_By_Player(&raw const (*(object).cast_const()))
                        }) {
                            (unsafe { ObjectClass::Unselect(&raw mut (*object)) });
                        } else {
                            (unsafe { ObjectClass::Select(&raw mut (*object), true) });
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
                        (unsafe { ObjectClass::Unselect(&raw mut (*object)) });
                    }
                    if (unsafe { ObjectClass::Select(&raw mut (*object), true) }) {
                        (unsafe { Unselect_All_Except_188(object) });
                        (unsafe {
                            MapClass::Set_Default_Mouse(this, MouseType_MOUSE_NORMAL, wsmall)
                        });
                    }
                }
                if (((action as i32) != (ActionType_ACTION_NONE as i32))
                    && ((action as i32) != (ActionType_ACTION_SELECT as i32)))
                    && ((action as i32) != (ActionType_ACTION_TOGGLE_SELECT as i32))
                {
                    let mut doflash: bool = true;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_64)) = true;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut FormMove_65)) = false;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut FormSpeed_66)) =
                        SpeedType_SPEED_WHEEL;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut FormMaxSpeed_67)) =
                        MPHType_MPH_LIGHT_SPEED;
                    if (((action as i32) == (ActionType_ACTION_MOVE as i32))
                        || ((action as i32) == (ActionType_ACTION_NOMOVE as i32)))
                        && ((unsafe {
                            DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_63,
                                )),
                            )
                        }) != 0)
                    {
                        let mut group: i32 = 254;
                        if (unsafe {
                            ObjectClass :: Is_Foot ( &raw const ( * ( ( * ( unsafe { DynamicVectorArrayClass_ObjectClass_ptr__20__0_ :: operator_index_5 ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_63)) , 0_u32 , ) } ) ) ) .cast_const() ) , )
                        }) {
                            group = (*((*(unsafe {
                                DynamicVectorArrayClass_ObjectClass_ptr__20__0_::operator_index_5(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_63,
                                    )),
                                    0_u32,
                                )
                            })) as *mut FootClass))
                                .Group;
                        }
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut FormMove_65)) = true;
                        {
                            let mut index: i32 = 0;
                            'loop_: while ((index)
                                < (unsafe {
                                    DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CurrentObject_63,
                                        )),
                                    )
                                }))
                            {
                                'for_body: {
                                    let mut tobject : *const ObjectClass = ( ( * ( unsafe { DynamicVectorArrayClass_ObjectClass_ptr__20__0_ :: operator_index_5 ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_63)) , ( index as u32 ) , ) } ) ) ) .cast_const() ;
                                    if (((unsafe { ObjectClass::Is_Foot(&raw const (*tobject)) })
                                        as i32)
                                        == (false as i32))
                                    {
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut FormMove_65,
                                        )) = false;
                                        break 'loop_;
                                    }
                                    let mut foot: *const FootClass =
                                        (tobject as *mut FootClass).cast_const();
                                    if (((*foot).Group) != (group))
                                        || (((*foot).XFormOffset as u32) == (2147483648_u32))
                                    {
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut FormMove_65,
                                        )) = false;
                                        break 'loop_;
                                    }
                                    let mut maxspeed: MPHType = (*(unsafe {
                                        TechnoClass::Techno_Type_Class(&raw const (*foot))
                                    }))
                                    .MaxSpeed;
                                    if ((maxspeed as i32)
                                        < ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut FormMaxSpeed_67,
                                        )) as i32))
                                    {
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut FormMaxSpeed_67,
                                        )) = maxspeed;
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut FormSpeed_66,
                                        )) = (*(unsafe {
                                            TechnoClass::Techno_Type_Class(&raw const (*foot))
                                        }))
                                        .Speed;
                                    }
                                }
                                index.postfix_inc();
                            }
                        }
                        if (*std::cell::LazyCell::force_mut(&mut *&raw mut FormMove_65)) {
                            {
                                let mut index: i32 = 0;
                                'loop_: while ((index)
                                    < (unsafe {
                                        LayerClass::Count(
                                            &raw const (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Logic_62,
                                            )),
                                        )
                                    }))
                                {
                                    'for_body: {
                                        let mut obj: *const ObjectClass = (unsafe {
                                            LayerClass::operator_index(
                                                &raw const (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Logic_62,
                                                )),
                                                index,
                                            )
                                        })
                                        .cast_const();
                                        if (unsafe {
                                            ObjectClass::Is_Selected_By_Player(&raw const (*obj))
                                        }) {
                                            break 'for_body;
                                        }
                                        if !(unsafe { ObjectClass::Is_Foot(&raw const (*obj)) }) {
                                            break 'for_body;
                                        }
                                        let mut foot: *const FootClass =
                                            (obj as *mut FootClass).cast_const();
                                        if !(unsafe {
                                            ObjectClass::Is_Owned_By_Player(&raw const (*foot))
                                        }) {
                                            break 'for_body;
                                        }
                                        if (((*foot).Group) == (group)) {
                                            (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut FormMove_65,
                                            )) = false;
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
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_63,
                                    )),
                                )
                            }))
                        {
                            'for_body: {
                                let mut tobject: *mut ObjectClass = (*(unsafe {
                                    DynamicVectorArrayClass_ObjectClass_ptr__20__0_ :: operator_index_5 ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_63)) , ( index as u32 ) , )
                                }));
                                if !((object).is_null()) {
                                    (unsafe {
                                        let _action: ActionType = (unsafe {
                                            ObjectClass::What_Action_24(
                                                &raw const (*(tobject).cast_const()),
                                                (object).cast_const(),
                                            )
                                        });
                                        let _object: *const ObjectClass = (object).cast_const();
                                        ObjectClass::Active_Click_With_22(
                                            &raw mut (*tobject),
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
                                        (*foot).IsFormationMove = (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut FormMove_65,
                                        ));
                                        if (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut FormMove_65,
                                        )) && (((*foot).Group) != (255))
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
                                        ObjectClass::Active_Click_With_23(
                                            &raw mut (*tobject),
                                            _action,
                                            newmove,
                                        )
                                    });
                                }
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_64)) =
                                    false;
                            }
                            index.postfix_inc();
                        }
                    }
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_64)) = true;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut FormMove_65)) = false;
                    if ((action as i32) == (ActionType_ACTION_REPAIR as i32))
                        && (((unsafe {
                            ObjectClass::What_Am_I(&raw const (*(object).cast_const()))
                        }) as i32)
                            == (RTTIType_RTTI_BUILDING as i32))
                    {
                        (unsafe {
                            let mut _ev: EventClass = <EventClass>::zero_init();
                            EventClass::construct_2(
                                &raw mut _ev,
                                EventClass_EventType_REPAIR,
                                (unsafe { TargetClass_174((object).cast_const()) }),
                            );
                            EventListClass::Add(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut OutList_94,
                                )),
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
                                        let mut _ev: EventClass = <EventClass>::zero_init();
                                        EventClass::construct_2(
                                            &raw mut _ev,
                                            EventClass_EventType_SELL,
                                            (unsafe { TargetClass_174((object).cast_const()) }),
                                        );
                                        EventListClass::Add(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut OutList_94,
                                            )),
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
                                let mut _ev: EventClass = <EventClass>::zero_init();
                                EventClass::construct_2(
                                    &raw mut _ev,
                                    EventClass_EventType_SELL,
                                    (unsafe { TargetClass_174((object).cast_const()) }),
                                );
                                EventListClass::Add(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut OutList_94,
                                    )),
                                    &mut _ev,
                                )
                            });
                        } else {
                            (unsafe {
                                let mut _ev: EventClass = <EventClass>::zero_init();
                                EventClass::construct_3(
                                    &raw mut _ev,
                                    EventClass_EventType_SELLCELL,
                                    cell,
                                );
                                EventListClass::Add(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut OutList_94,
                                    )),
                                    &mut _ev,
                                )
                            });
                        }
                    }
                    if ((action as i32) == (ActionType_ACTION_NUKE_BOMB as i32)) {
                        (unsafe {
                            let mut _ev: EventClass = <EventClass>::zero_init();
                            EventClass::construct_4(
                                &raw mut _ev,
                                EventClass_EventType_SPECIAL_PLACE,
                                SpecialWeaponType_SPC_NUCLEAR_BOMB,
                                cell,
                            );
                            EventListClass::Add(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut OutList_94,
                                )),
                                &mut _ev,
                            )
                        });
                    }
                    if ((action as i32) == (ActionType_ACTION_PARA_BOMB as i32)) {
                        (unsafe {
                            let mut _ev: EventClass = <EventClass>::zero_init();
                            EventClass::construct_4(
                                &raw mut _ev,
                                EventClass_EventType_SPECIAL_PLACE,
                                SpecialWeaponType_SPC_PARA_BOMB,
                                cell,
                            );
                            EventListClass::Add(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut OutList_94,
                                )),
                                &mut _ev,
                            )
                        });
                    }
                    if ((action as i32) == (ActionType_ACTION_PARA_INFANTRY as i32)) {
                        (unsafe {
                            let mut _ev: EventClass = <EventClass>::zero_init();
                            EventClass::construct_4(
                                &raw mut _ev,
                                EventClass_EventType_SPECIAL_PLACE,
                                SpecialWeaponType_SPC_PARA_INFANTRY,
                                cell,
                            );
                            EventListClass::Add(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut OutList_94,
                                )),
                                &mut _ev,
                            )
                        });
                    }
                    if ((action as i32) == (ActionType_ACTION_SPY_MISSION as i32)) {
                        (unsafe {
                            let mut _ev: EventClass = <EventClass>::zero_init();
                            EventClass::construct_4(
                                &raw mut _ev,
                                EventClass_EventType_SPECIAL_PLACE,
                                SpecialWeaponType_SPC_SPY_MISSION,
                                cell,
                            );
                            EventListClass::Add(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut OutList_94,
                                )),
                                &mut _ev,
                            )
                        });
                    }
                    if ((action as i32) == (ActionType_ACTION_IRON_CURTAIN as i32)) {
                        (unsafe {
                            let mut _ev: EventClass = <EventClass>::zero_init();
                            EventClass::construct_4(
                                &raw mut _ev,
                                EventClass_EventType_SPECIAL_PLACE,
                                SpecialWeaponType_SPC_IRON_CURTAIN,
                                cell,
                            );
                            EventListClass::Add(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut OutList_94,
                                )),
                                &mut _ev,
                            )
                        });
                    }
                    if ((action as i32) == (ActionType_ACTION_CHRONOSPHERE as i32)) {
                        (unsafe {
                            let mut _ev: EventClass = <EventClass>::zero_init();
                            EventClass::construct_4(
                                &raw mut _ev,
                                EventClass_EventType_SPECIAL_PLACE,
                                SpecialWeaponType_SPC_CHRONOSPHERE,
                                cell,
                            );
                            EventListClass::Add(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut OutList_94,
                                )),
                                &mut _ev,
                            )
                        });
                    }
                    if ((action as i32) == (ActionType_ACTION_CHRONO2 as i32)) {
                        (unsafe {
                            let mut _ev: EventClass = <EventClass>::zero_init();
                            EventClass::construct_4(
                                &raw mut _ev,
                                EventClass_EventType_SPECIAL_PLACE,
                                (SpecialWeaponType_SPC_COUNT),
                                cell,
                            );
                            EventListClass::Add(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut OutList_94,
                                )),
                                &mut _ev,
                            )
                        });
                    }
                }
                (*this).IsTentative = (false as u32);
            }
        }
    }
}
impl DisplayClass {
    unsafe fn Mouse_Left_Press(this: *mut Self, mut x: i32, mut y: i32) {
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
}
impl DisplayClass {
    unsafe fn Mouse_Left_Held(this: *mut Self, mut x: i32, mut y: i32) {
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
                (unsafe { MapClass::Flag_To_Redraw(this, false) });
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
                    (unsafe { MapClass::Flag_To_Redraw(this, false) });
                    let mut index: i32 = 0_i32;
                    index = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            LayerClass::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Layer_104,
                                ))[(LayerType_LAYER_TOP) as usize],
                            )
                        }))
                    {
                        'for_body: {
                            (unsafe {
                                ObjectClass::Mark(
                                    &raw mut (*(unsafe {
                                        LayerClass::operator_index(
                                            &raw const (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Layer_104,
                                            ))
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
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Layer_104,
                                ))[(LayerType_LAYER_AIR) as usize],
                            )
                        }))
                    {
                        'for_body: {
                            (unsafe {
                                ObjectClass::Mark(
                                    &raw mut (*(unsafe {
                                        LayerClass::operator_index(
                                            &raw const (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Layer_104,
                                            ))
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
}
impl DisplayClass {
    pub unsafe fn Set_Tactical_Position(this: *mut Self, mut coord: u32) {
        let mut xx: i32 = 0;
        let mut yy: i32 = 0;
        (unsafe {
            let _w: i32 = ((*this).TacLeptonWidth as i32);
            let _h: i32 = ((*this).TacLeptonHeight as i32);
            let _width: i32 = (((unsafe { Cell_To_Lepton_42((*this).MapCellWidth) }) as i32)
                + (*std::cell::LazyCell::force_mut(
                    &mut *&raw mut GlyphXClientSidebarWidthInLeptons_88,
                )));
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
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_86)) != 0) {
            (*this).TacticalCoord = coord;
        }
        (*this).DesiredTacticalCoord = coord;
        (*this).IsToRedraw = (true as u32);
        (unsafe { MapClass::Flag_To_Redraw(this, false) });
    }
}
impl DisplayClass {
    pub unsafe fn Compute_Start_Pos(this: *mut Self, x: *mut i32, y: *mut i32) {
        (*x) = 0;
        (*y) = 0;
        let mut num: i32 = 0;
        let mut i: i32 = 0_i32;
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                TypedPtrList_InfantryClass_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_57)),
                )
            }))
        {
            'for_body: {
                let mut infp: *mut InfantryClass = (unsafe {
                    TypedPtrList_InfantryClass_::Ptr(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_57)),
                        i,
                    )
                });
                if (!((*infp).IsInLimbo))
                    && (unsafe { ObjectClass::Is_Owned_By_Player(&raw const (*infp)) })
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
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_58)),
                )
            }))
        {
            'for_body: {
                let mut unitp: *mut UnitClass = (unsafe {
                    TypedPtrList_UnitClass_::Ptr(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_58)),
                        i,
                    )
                });
                if (!((*unitp).IsInLimbo))
                    && (unsafe { ObjectClass::Is_Owned_By_Player(&raw const (*unitp)) })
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
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_59)),
                )
            }))
        {
            'for_body: {
                let mut bldgp: *mut BuildingClass = (unsafe {
                    TypedPtrList_BuildingClass_::Ptr(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_59)),
                        i,
                    )
                });
                if (!((*bldgp).IsInLimbo))
                    && (unsafe { ObjectClass::Is_Owned_By_Player(&raw const (*bldgp)) })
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
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_60)),
                )
            }))
        {
            'for_body: {
                let mut bldgp: *mut VesselClass = (unsafe {
                    TypedPtrList_VesselClass_::Ptr(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_60)),
                        i,
                    )
                });
                if (!((*bldgp).IsInLimbo))
                    && (unsafe { ObjectClass::Is_Owned_By_Player(&raw const (*bldgp)) })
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
}
impl DisplayClass {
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
            if (mode) && ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_56))).BScan) {
                (*this).IsSellMode = (true as u32);
                (unsafe { Unselect_All_187() });
            } else {
                (*this).IsSellMode = (false as u32);
                (unsafe { MapClass::Revert_Mouse_Shape(this) });
            }
        }
    }
}
impl DisplayClass {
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
            if (mode) && ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_56))).BScan) {
                (*this).IsRepairMode = (true as u32);
                (unsafe { Unselect_All_187() });
            } else {
                (*this).IsRepairMode = (false as u32);
                (unsafe { MapClass::Revert_Mouse_Shape(this) });
            }
        }
    }
}
impl DisplayClass {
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
}
impl DisplayClass {
    pub unsafe fn Closest_Free_Spot(this: *const Self, mut coord: u32, mut any: bool) -> u32 {
        if (((coord as i64) & (2147516416_i64)) != 0) {
            return ((8388736) as u32);
        }
        return (unsafe {
            let _coord: u32 = coord;
            CellClass::Closest_Free_Spot(
                &raw const (*(unsafe {
                    MapClass::operator_index_25(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)),
                        coord,
                    )
                })),
                _coord,
                any,
            )
        });
    }
}
impl DisplayClass {
    pub unsafe fn Is_Spot_Free(this: *const Self, mut coord: u32) -> bool {
        return (unsafe {
            let _spot: i32 = (unsafe { CellClass::Spot_Index(coord) });
            CellClass::Is_Spot_Free(
                &raw const (*(unsafe {
                    MapClass::operator_index_25(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)),
                        coord,
                    )
                })),
                _spot,
            )
        });
    }
}
impl DisplayClass {
    pub unsafe fn Center_Map(this: *mut Self, mut center: u32) -> u32 {
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let mut centerit: bool = false;
        if ((unsafe {
            DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_63)),
            )
        }) != 0)
        {
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_63,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut coord: u32 = (unsafe {
                            ObjectClass :: Center_Coord ( &raw const ( * ( ( * ( unsafe { DynamicVectorArrayClass_ObjectClass_ptr__20__0_ :: operator_index_5 ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_63)) , ( index as u32 ) , ) } ) ) ) .cast_const() ) , )
                        });
                        x += ((unsafe { Coord_X_31(coord) }) as i32);
                        y += ((unsafe { Coord_Y_32(coord) }) as i32);
                    }
                    index.postfix_inc();
                }
            }
            x /= (unsafe {
                DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_63)),
                )
            });
            y /= (unsafe {
                DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_63)),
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
}
impl DisplayClass {
    pub unsafe fn Encroach_Shadow(this: *mut Self, mut house: *mut HouseClass) {
        let mut cell: i16 = 0_i16;
        cell = 0_i16;
        'loop_: while ((cell as i32) < ((128) * (128))) {
            'for_body: {
                if !(unsafe { MapClass::In_Radar(this, cell) }) {
                    break 'for_body;
                }
                let mut cellptr: *mut CellClass =
                    (&mut (*(unsafe { MapClass::operator_index_26(&raw mut (*this), cell) }))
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
                if !(unsafe { MapClass::In_Radar(this, cell) }) {
                    break 'for_body;
                }
                if (*(unsafe { MapClass::operator_index_26(&raw mut (*this), cell) })).IsToShroud {
                    (*(unsafe { MapClass::operator_index_26(&raw mut (*this), cell) }))
                        .IsToShroud = false;
                    (unsafe { DisplayClass::Shroud_Cell(this, cell, house) });
                }
            }
            cell.postfix_inc();
        }
        (unsafe { DisplayClass::All_To_Look(this, house, false) });
        (unsafe { MapClass::Flag_To_Redraw(this, true) });
    }
}
impl DisplayClass {
    pub unsafe fn Shroud_Cell(this: *mut Self, mut cell: i16, mut house: *mut HouseClass) {
        if (*house).IsGPSActive {
            if (unsafe {
                CellClass::Is_Jamming(
                    &raw const (*(unsafe { MapClass::operator_index_26(&raw mut (*this), cell) })),
                    house,
                )
            }) {
                return;
            }
        }
        if !(unsafe { MapClass::In_Radar(this, cell) }) {
            return;
        }
        let mut cellptr: *mut CellClass =
            (&mut (*(unsafe { MapClass::operator_index_26(&raw mut (*this), cell) }))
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
                            (&mut (*(unsafe { MapClass::operator_index_26(&raw mut (*this), c) }))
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
}
impl DisplayClass {
    pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) {
        let name: *const libc::c_char = c"Map".as_ptr();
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
        (unsafe { MapClass::Set_Map_Dimensions(this, x, y, w, h) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_82)).Theater = (unsafe {
            CCINIClass::Get_TheaterType(
                &raw const (*ini),
                name,
                c"Theater".as_ptr(),
                TheaterType_THEATER_TEMPERATE,
            )
        });
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_82)).Theater as i32)
            == (TheaterType_THEATER_NONE as i32))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_82)).Theater =
                TheaterType_THEATER_TEMPERATE;
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_82)).Theater as i32)
            != ((*std::cell::LazyCell::force_mut(&mut *&raw mut LastTheater_78)) as i32))
        {
            (unsafe { Reset_Theater_Shapes_217() });
        }
        (unsafe {
            MapClass::Init(
                this,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_82)).Theater,
            )
        });
        (unsafe {
            TerrainTypeClass::Init(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_82)).Theater,
            )
        });
        (unsafe {
            TemplateTypeClass::Init(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_82)).Theater,
            )
        });
        (unsafe {
            OverlayTypeClass::Init(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_82)).Theater,
            )
        });
        (unsafe {
            UnitTypeClass::Init((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_82)).Theater)
        });
        (unsafe {
            InfantryTypeClass::Init(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_82)).Theater,
            )
        });
        (unsafe {
            BuildingTypeClass::Init(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_82)).Theater,
            )
        });
        (unsafe {
            BulletTypeClass::Init((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_82)).Theater)
        });
        (unsafe {
            AnimTypeClass::Init((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_82)).Theater)
        });
        (unsafe {
            AircraftTypeClass::Init(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_82)).Theater,
            )
        });
        (unsafe {
            VesselTypeClass::Init((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_82)).Theater)
        });
        (unsafe {
            SmudgeTypeClass::Init((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_82)).Theater)
        });
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut WAYPT_COUNT_26))) {
                'for_body: {
                    let mut buf: [libc::c_char; 20] = [(0 as libc::c_char); 20];
                    (unsafe {
                        sprintf_233(buf.as_mut_ptr(), c"%d".as_ptr(), Box::new([(i).into()]))
                    });
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_82)).Waypoint
                        [(i) as usize] = ((unsafe {
                        CCINIClass::Get_Int(
                            &raw const (*ini),
                            c"Waypoints".as_ptr(),
                            (buf.as_mut_ptr()).cast_const(),
                            -1_i32,
                        )
                    }) as i16);
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_82)).Waypoint
                        [(i) as usize] as i32)
                        != (-1_i32))
                    {
                        (*(unsafe {
                            MapClass::operator_index_26(
                                &raw mut (*this),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_82)).Waypoint
                                    [(i) as usize],
                            )
                        }))
                        .IsWaypoint = true;
                    }
                }
                i.postfix_inc();
            }
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_82)).Waypoint
            [(*std::cell::LazyCell::force_mut(&mut *&raw mut WAYPT_HOME_23)) as usize]
            as i32)
            == (-1_i32))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_82)).Waypoint
                [(*std::cell::LazyCell::force_mut(&mut *&raw mut WAYPT_HOME_23)) as usize] = (unsafe {
                let _x: i32 = (((*this).MapCellX) + ((5) * (2)));
                let _y: i32 = (((*this).MapCellY) + ((4) * (2)));
                XY_Cell_29(_x, _y)
            });
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_82)).Views[(0) as usize] = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_82)).Views[(1) as usize] = {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_82)).Views[(2) as usize] = {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_82)).Views[(3) as usize] =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_82)).Waypoint
                            [(*std::cell::LazyCell::force_mut(&mut *&raw mut WAYPT_HOME_23))
                                as usize];
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_82)).Views[(3) as usize]
                };
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_82)).Views[(2) as usize]
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_82)).Views[(1) as usize]
        };
        (unsafe {
            DisplayClass::Set_Tactical_Position(
                this,
                (unsafe {
                    Cell_Coord_34(
                        (((((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_82)).Waypoint
                            [(*std::cell::LazyCell::force_mut(&mut *&raw mut WAYPT_HOME_23))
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
                    let mut cellentry: *const libc::c_char = (unsafe {
                        CCINIClass::Get_Entry(&raw const (*ini), c"CellTriggers".as_ptr(), index)
                    });
                    let mut tp: *mut TriggerTypeClass = (unsafe {
                        CCINIClass::Get_TriggerType(
                            &raw const (*ini),
                            c"CellTriggers".as_ptr(),
                            cellentry,
                        )
                    });
                    let mut cell: i16 = ((unsafe { atoi_240(cellentry) }) as i16);
                    if (!((tp).is_null()))
                        && (!(unsafe {
                            TriggerPtr::Is_Valid(
                                &raw const (*(unsafe {
                                    MapClass::operator_index_26(&raw mut (*this), cell)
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
                                        MapClass::operator_index_26(&raw mut (*this), cell)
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
            let _buffer: *mut ::libc::c_void =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut _staging_buffer_81)).as_mut_ptr()
                    as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<[libc::c_char; 32000]>() as i32);
            CCINIClass::Get_UUBlock(
                &raw const (*ini),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MAPPACK_241)),
                _buffer,
                _size,
            )
        });
        object_unsafe!(
            bstraw,
            BufferStraw(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut _staging_buffer_81)).as_mut_ptr()
                    as *mut ::libc::c_void),
                len
            )
        );
        (unsafe {
            MapClass::Read_Binary(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)),
                &mut bstraw,
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LastTheater_78)) =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_82)).Theater;
    }
}
static mut MAPPACK_241: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { c"MapPack".as_ptr() });
impl DisplayClass {
    pub unsafe fn Write_INI(this: *mut Self, ini: *mut CCINIClass) {
        let mut entry: [libc::c_char; 20] = [(0 as libc::c_char); 20];
        (unsafe {
            CCINIClass::Clear(
                &raw mut (*ini),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut NAME_242)),
            )
        });
        (unsafe {
            CCINIClass::Put_TheaterType(
                &raw mut (*ini),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut NAME_242)),
                c"Theater".as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_82)).Theater,
            )
        });
        (unsafe {
            CCINIClass::Put_Int(
                &raw mut (*ini),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut NAME_242)),
                c"X".as_ptr(),
                (*this).MapCellX,
            )
        });
        (unsafe {
            CCINIClass::Put_Int(
                &raw mut (*ini),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut NAME_242)),
                c"Y".as_ptr(),
                (*this).MapCellY,
            )
        });
        (unsafe {
            CCINIClass::Put_Int(
                &raw mut (*ini),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut NAME_242)),
                c"Width".as_ptr(),
                (*this).MapCellWidth,
            )
        });
        (unsafe {
            CCINIClass::Put_Int(
                &raw mut (*ini),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut NAME_242)),
                c"Height".as_ptr(),
                (*this).MapCellHeight,
            )
        });
        (unsafe {
            CCINIClass::Clear(
                &raw mut (*ini),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut WAYNAME_243)),
            )
        });
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut WAYPT_COUNT_26))) {
                'for_body: {
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_82)).Waypoint
                        [(i) as usize] as i32)
                        != (-1_i32))
                    {
                        (unsafe {
                            sprintf_233(entry.as_mut_ptr(), c"%d".as_ptr(), Box::new([(i).into()]))
                        });
                        (unsafe {
                            CCINIClass::Put_Int(
                                &raw mut (*ini),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut WAYNAME_243)),
                                (entry.as_mut_ptr()).cast_const(),
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_82)).Waypoint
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
                (*std::cell::LazyCell::force_mut(&mut *&raw mut CELLTRIG_244)),
            )
        });
        {
            let mut cell: i16 = 0_i16;
            'loop_: while ((cell as i32) < ((128) * (128))) {
                'for_body: {
                    if (unsafe {
                        TriggerPtr::Is_Valid(
                            &raw const (*(unsafe {
                                MapClass::operator_index_26(&raw mut (*this), cell)
                            }))
                            .Trigger,
                        )
                    }) {
                        let mut tp: *mut TriggerClass = (unsafe {
                            TriggerPtr::to_pmutTriggerClass(
                                &raw const (*(unsafe {
                                    MapClass::operator_index_26(&raw mut (*this), cell)
                                }))
                                .Trigger,
                            )
                        });
                        if !((tp).is_null()) {
                            (unsafe {
                                sprintf_233(
                                    entry.as_mut_ptr(),
                                    c"%d".as_ptr(),
                                    Box::new([(cell as i32).into()]),
                                )
                            });
                            (unsafe {
                                CCINIClass::Put_TriggerType(
                                    &raw mut (*ini),
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut CELLTRIG_244)),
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
        object_unsafe!(
            bpipe,
            BufferPipe(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut _staging_buffer_81)).as_mut_ptr()
                    as *mut ::libc::c_void),
                (::std::mem::size_of::<[libc::c_char; 32000]>() as i32)
            )
        );
        let mut len: i32 = (unsafe {
            MapClass::Write_Binary(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_124)),
                &mut bpipe,
            )
        });
        (unsafe {
            CCINIClass::Clear(
                &raw mut (*ini),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MAPPACK_245)),
            )
        });
        if (len != 0) {
            (unsafe {
                CCINIClass::Put_UUBlock(
                    &raw mut (*ini),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MAPPACK_245)),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut _staging_buffer_81))
                        .as_mut_ptr() as *const ::libc::c_void),
                    len,
                )
            });
        }
    }
}
static mut NAME_242: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { c"Map".as_ptr() });
static mut WAYNAME_243: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { c"Waypoints".as_ptr() });
static mut CELLTRIG_244: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { c"CellTriggers".as_ptr() });
static mut MAPPACK_245: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { c"MapPack".as_ptr() });
impl DisplayClass {
    pub unsafe fn All_To_Look(this: *mut Self, mut house: *mut HouseClass, mut units_only: bool) {
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    LayerClass::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Layer_104))
                            [(LayerType_LAYER_GROUND) as usize],
                    )
                }))
            {
                'for_body: {
                    let mut object: *mut ObjectClass = (unsafe {
                        LayerClass::operator_index(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Layer_104))
                                [(LayerType_LAYER_GROUND) as usize],
                            index,
                        )
                    });
                    if (!((object).is_null()))
                        && (unsafe { ObjectClass::Is_Techno(&raw const (*(object).cast_const())) })
                    {
                        let mut tech: *mut TechnoClass = (object as *mut TechnoClass);
                        if (((unsafe { ObjectClass::What_Am_I(&raw const (*tech)) }) as i32)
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
                                (unsafe { ObjectClass::Look(&raw mut (*object)) });
                            }
                        } else {
                            if ((((unsafe { ObjectClass::What_Am_I(&raw const (*tech)) }) as i32)
                                == (RTTIType_RTTI_BUILDING as i32))
                                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_92))
                                    .IsAllyReveal))
                                && (unsafe {
                                    HouseClass::Is_Ally_5(
                                        &raw const (*((*tech).House).cast_const()),
                                        house,
                                    )
                                })
                            {
                                (unsafe { ObjectClass::Look(&raw mut (*tech)) });
                            }
                        }
                    }
                }
                index.postfix_inc();
            }
        }
    }
}
impl DisplayClass {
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
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Layer_104))
                            [(LayerType_LAYER_GROUND) as usize],
                    )
                }))
            {
                'for_body: {
                    let mut object: *mut ObjectClass = (unsafe {
                        LayerClass::operator_index(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Layer_104))
                                [(LayerType_LAYER_GROUND) as usize],
                            index,
                        )
                    });
                    if (!((object).is_null()))
                        && (unsafe { ObjectClass::Is_Techno(&raw const (*(object).cast_const())) })
                    {
                        let mut tech: *mut TechnoClass = (object as *mut TechnoClass);
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_91)).Type
                            as i32)
                            != (GameType_GAME_GLYPHX_MULTIPLAYER as i32))
                        {
                            if (*(*tech).House).IsPlayerControl {
                                if ((*tech).IsDiscoveredByPlayer)
                                    && ((unsafe {
                                        Distance_52(
                                            (unsafe {
                                                ObjectClass::Center_Coord(&raw const (*tech))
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
                                    (unsafe { ObjectClass::Look(&raw mut (*object)) });
                                }
                            } else {
                                if (((((unsafe { ObjectClass::What_Am_I(&raw const (*tech)) })
                                    as i32)
                                    == (RTTIType_RTTI_BUILDING as i32))
                                    && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_92))
                                        .IsAllyReveal))
                                    && (unsafe {
                                        HouseClass::Is_Ally_5(
                                            &raw const (*((*tech).House).cast_const()),
                                            (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut PlayerPtr_56,
                                            )),
                                        )
                                    }))
                                    && ((unsafe {
                                        Distance_52(
                                            (unsafe {
                                                ObjectClass::Center_Coord(&raw const (*tech))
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
                                    (unsafe { ObjectClass::Look(&raw mut (*tech)) });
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
                                                ObjectClass::Center_Coord(&raw const (*tech))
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
                                        (unsafe { ObjectClass::Look(&raw mut (*object)) });
                                    }
                                } else {
                                    if (((((unsafe { ObjectClass::What_Am_I(&raw const (*tech)) })
                                        as i32)
                                        == (RTTIType_RTTI_BUILDING as i32))
                                        && ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Rule_92,
                                        ))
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
                                                    ObjectClass::Center_Coord(&raw const (*tech))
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
                                        (unsafe { ObjectClass::Look(&raw mut (*tech)) });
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
}
impl DisplayClass {
    pub unsafe fn Flag_Cell(this: *mut Self, mut cell: i16) {
        (unsafe { MapClass::Flag_To_Redraw(this, false) });
        (*this).IsToRedraw = (true as u32);
        (*(unsafe {
            BooleanVectorClass::operator_index_8(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CellRedraw_122)),
                (cell as i32),
            )
        })) = true;
    }
}
pub static mut _priority_actions_246: std::cell::LazyCell<[ActionType; 7]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            ActionType_ACTION_ATTACK,
            ActionType_ACTION_ENTER,
            ActionType_ACTION_HEAL,
            ActionType_ACTION_REPAIR,
            ActionType_ACTION_SABOTAGE,
            ActionType_ACTION_CAPTURE,
            ActionType_ACTION_MOVE,
        ]
    });
pub unsafe fn get_action_priority_247(mut action: ActionType) -> i32 {
    {
        let mut i: i32 = 0;
        'loop_: while ((i as usize)
            < ((::std::mem::size_of::<[ActionType; 7]>() as usize)
                .wrapping_div((::std::mem::size_of::<ActionType>() as usize))))
        {
            'for_body: {
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut _priority_actions_246))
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
    object_unsafe!(checked_types, DynamicVectorClass_const_ObjectTypeClass_ptr_);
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
    object_unsafe!(checked_types, DynamicVectorClass_const_ObjectTypeClass_ptr_);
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
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_63)),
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
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_63)),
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
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_63)),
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
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_63)),
                )
            }),
            cell,
        )
    });
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const LEFTPRESS_8);
    std::cell::LazyCell::force(&*&raw const LEFTHELD_9);
    std::cell::LazyCell::force(&*&raw const LEFTRELEASE_10);
    std::cell::LazyCell::force(&*&raw const LEFTUP_11);
    std::cell::LazyCell::force(&*&raw const RIGHTPRESS_12);
    std::cell::LazyCell::force(&*&raw const RIGHTHELD_13);
    std::cell::LazyCell::force(&*&raw const RIGHTRELEASE_14);
    std::cell::LazyCell::force(&*&raw const RIGHTUP_15);
    std::cell::LazyCell::force(&*&raw const KEYBOARD_INPUT_16);
    std::cell::LazyCell::force(&*&raw const SHAPE_NORMAL_17);
    std::cell::LazyCell::force(&*&raw const SHAPE_WIN_REL_18);
    std::cell::LazyCell::force(&*&raw const SHAPE_CENTER_19);
    std::cell::LazyCell::force(&*&raw const SHAPE_FADING_20);
    std::cell::LazyCell::force(&*&raw const SHAPE_GHOST_21);
    std::cell::LazyCell::force(&*&raw const VOX_DEPLOY_22);
    std::cell::LazyCell::force(&*&raw const WAYPT_HOME_23);
    std::cell::LazyCell::force(&*&raw const WAYPT_REINF_24);
    std::cell::LazyCell::force(&*&raw const WAYPT_SPECIAL_25);
    std::cell::LazyCell::force(&*&raw const WAYPT_COUNT_26);
    std::cell::LazyCell::force(&*&raw const TARGET_NONE_54);
    std::cell::LazyCell::force(&*&raw const Stub_MouseX_98);
    std::cell::LazyCell::force(&*&raw const Stub_MouseY_99);
    std::cell::LazyCell::force(&*&raw const Stub_ShiftDown_100);
    std::cell::LazyCell::force(&*&raw const Stub_TargetLegalFlag_101);
    std::cell::LazyCell::force(&*&raw const Stub_AsObjectPtr_102);
    std::cell::LazyCell::force(&*&raw const Stub_TypeInitCount_103);
    std::cell::LazyCell::force(&*&raw const Stub_TypeInitLast_125);
    std::cell::LazyCell::force(&*&raw const Stub_HideMouseCount_126);
    std::cell::LazyCell::force(&*&raw const Stub_ShowMouseCount_127);
    std::cell::LazyCell::force(&*&raw const Stub_SpeakCount_128);
    std::cell::LazyCell::force(&*&raw const Stub_SpeakLast_129);
    std::cell::LazyCell::force(&*&raw const Stub_GlyphXCount_130);
    std::cell::LazyCell::force(&*&raw const Stub_GlyphXChecksum_131);
    std::cell::LazyCell::force(&*&raw const Stub_ChangeWindowCount_132);
    std::cell::LazyCell::force(&*&raw const Stub_ChangeWindowLast_133);
    std::cell::LazyCell::force(&*&raw const Stub_ResetTheaterCount_134);
    std::cell::LazyCell::force(&*&raw const Stub_PaletteBuildCount_135);
    std::cell::LazyCell::force(&*&raw const Stub_RetrieveCount_136);
    std::cell::LazyCell::force(&*&raw const Stub_LastRetrieveName_137);
    std::cell::LazyCell::force(&*&raw const Stub_LoadAllocCount_138);
    std::cell::LazyCell::force(&*&raw const Stub_FindOrMakeCount_139);
    std::cell::LazyCell::force(&*&raw const Stub_UnselectAllCount_140);
    std::cell::LazyCell::force(&*&raw const Stub_BenchCounts_141);
    std::cell::LazyCell::force(&*&raw const Stub_RandomIndex_142);
    std::cell::LazyCell::force(&*&raw const Stub_RandomValues_143);
    std::cell::LazyCell::force(&*&raw const Stub_RandomValueCount_144);
    std::cell::LazyCell::force(&*&raw const Stub_StringWidthPerChar_145);
    std::cell::LazyCell::force(&*&raw const Stub_StringWidthOverride_146);
    std::cell::LazyCell::force(&*&raw const Stub_DrawShapeCount_147);
    std::cell::LazyCell::force(&*&raw const Stub_DrawShapeLastNum_148);
    std::cell::LazyCell::force(&*&raw const Stub_DrawShapeLastX_149);
    std::cell::LazyCell::force(&*&raw const Stub_DrawShapeLastY_150);
    std::cell::LazyCell::force(&*&raw const Stub_DrawShapeLastWindow_151);
    std::cell::LazyCell::force(&*&raw const Stub_DrawShapeLastFlags_152);
    std::cell::LazyCell::force(&*&raw const TemplateStubTable_179);
    std::cell::LazyCell::force(&*&raw const OverlayStubTable_180);
    std::cell::LazyCell::force(&*&raw const SmudgeStubTable_181);
    std::cell::LazyCell::force(&*&raw const HouseTypeTable_55);
    std::cell::LazyCell::force(&*&raw const HouseTable_184);
    std::cell::LazyCell::force(&*&raw const HouseInitFlag_185);
    std::cell::LazyCell::force(&*&raw const PlayerPtr_56);
    std::cell::LazyCell::force(&*&raw const DummyType_186);
    std::cell::LazyCell::force(&*&raw const Infantry_57);
    std::cell::LazyCell::force(&*&raw const Units_58);
    std::cell::LazyCell::force(&*&raw const Buildings_59);
    std::cell::LazyCell::force(&*&raw const Vessels_60);
    std::cell::LazyCell::force(&*&raw const Aircraft_61);
    std::cell::LazyCell::force(&*&raw const Logic_62);
    std::cell::LazyCell::force(&*&raw const CurrentObject_63);
    std::cell::LazyCell::force(&*&raw const AllowVoice_64);
    std::cell::LazyCell::force(&*&raw const FormMove_65);
    std::cell::LazyCell::force(&*&raw const FormSpeed_66);
    std::cell::LazyCell::force(&*&raw const FormMaxSpeed_67);
    std::cell::LazyCell::force(&*&raw const TriggerPool_189);
    std::cell::LazyCell::force(&*&raw const TriggerPoolCount_190);
    std::cell::LazyCell::force(&*&raw const SeenBuff_68);
    std::cell::LazyCell::force(&*&raw const HidPage_69);
    std::cell::LazyCell::force(&*&raw const SeenPage_70);
    std::cell::LazyCell::force(&*&raw const LogicPageStorage_193);
    std::cell::LazyCell::force(&*&raw const LogicPage_71);
    std::cell::LazyCell::force(&*&raw const GamePalette_72);
    std::cell::LazyCell::force(&*&raw const OriginalPalette_73);
    std::cell::LazyCell::force(&*&raw const ColorRemaps_74);
    std::cell::LazyCell::force(&*&raw const Theaters_75);
    std::cell::LazyCell::force(&*&raw const TheaterBufferObj_201);
    std::cell::LazyCell::force(&*&raw const TheaterBuffer_76);
    std::cell::LazyCell::force(&*&raw const FastKey_77);
    std::cell::LazyCell::force(&*&raw const LastTheater_78);
    std::cell::LazyCell::force(&*&raw const TheaterData_80);
    std::cell::LazyCell::force(&*&raw const DummyIconset_202);
    std::cell::LazyCell::force(&*&raw const DummyIconsetInit_203);
    std::cell::LazyCell::force(&*&raw const INISection_206);
    std::cell::LazyCell::force(&*&raw const INIEntry_207);
    std::cell::LazyCell::force(&*&raw const INIValue_208);
    std::cell::LazyCell::force(&*&raw const INITrig_209);
    std::cell::LazyCell::force(&*&raw const INICount_210);
    std::cell::LazyCell::force(&*&raw const UUData_213);
    std::cell::LazyCell::force(&*&raw const UULen_214);
    std::cell::LazyCell::force(&*&raw const UUSection_215);
    std::cell::LazyCell::force(&*&raw const _staging_buffer_81);
    std::cell::LazyCell::force(&*&raw const Scen_82);
    std::cell::LazyCell::force(&*&raw const Debug_Map_83);
    std::cell::LazyCell::force(&*&raw const Debug_Unshroud_84);
    std::cell::LazyCell::force(&*&raw const PassedProximity_85);
    std::cell::LazyCell::force(&*&raw const ScenarioInit_86);
    std::cell::LazyCell::force(&*&raw const ShareAllyVisibility_87);
    std::cell::LazyCell::force(&*&raw const GlyphXClientSidebarWidthInLeptons_88);
    std::cell::LazyCell::force(&*&raw const WindowList_89);
    std::cell::LazyCell::force(&*&raw const Window_90);
    std::cell::LazyCell::force(&*&raw const Session_91);
    std::cell::LazyCell::force(&*&raw const Rule_92);
    std::cell::LazyCell::force(&*&raw const Options_93);
    std::cell::LazyCell::force(&*&raw const OutList_94);
    std::cell::LazyCell::force(&*&raw const ChronalVortex_95);
    std::cell::LazyCell::force(&*&raw const KeyboardObj_218);
    std::cell::LazyCell::force(&*&raw const Keyboard_96);
    std::cell::LazyCell::force(&*&raw const Buttons_97);
    std::cell::LazyCell::force(&*&raw const Map_124);
    std::cell::LazyCell::force(&*&raw const Layer_104);
    std::cell::LazyCell::force(&*&raw const FadingBrighten_105);
    std::cell::LazyCell::force(&*&raw const FadingShade_106);
    std::cell::LazyCell::force(&*&raw const FadingWayDark_107);
    std::cell::LazyCell::force(&*&raw const FadingLight_108);
    std::cell::LazyCell::force(&*&raw const FadingGreen_109);
    std::cell::LazyCell::force(&*&raw const FadingYellow_110);
    std::cell::LazyCell::force(&*&raw const FadingRed_111);
    std::cell::LazyCell::force(&*&raw const TranslucentTable_112);
    std::cell::LazyCell::force(&*&raw const WhiteTranslucentTable_113);
    std::cell::LazyCell::force(&*&raw const MouseTranslucentTable_114);
    std::cell::LazyCell::force(&*&raw const TransIconset_115);
    std::cell::LazyCell::force(&*&raw const UnitShadow_116);
    std::cell::LazyCell::force(&*&raw const UnitShadowAir_117);
    std::cell::LazyCell::force(&*&raw const SpecialGhost_118);
    std::cell::LazyCell::force(&*&raw const ShadowShapes_120);
    std::cell::LazyCell::force(&*&raw const ShadowTrans_121);
    std::cell::LazyCell::force(&*&raw const CellRedraw_122);
    std::cell::LazyCell::force(&*&raw const TacButton_119);
    std::cell::LazyCell::force(&*&raw const IgnoreViewConstraints_123);
    std::cell::LazyCell::force(&*&raw const TEX_X_223);
    std::cell::LazyCell::force(&*&raw const TEX_Y_224);
    std::cell::LazyCell::force(&*&raw const TEX_W_225);
    std::cell::LazyCell::force(&*&raw const _priority_actions_246);
}
