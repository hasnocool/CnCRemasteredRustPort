use std::ffi::{c_char, c_void};
pub type RTTIType = u8;
pub const RTTIType_RTTI_NONE: RTTIType = 0;
pub const RTTIType_RTTI_AIRCRAFT: RTTIType = 1;
pub const RTTIType_RTTI_AIRCRAFTTYPE: RTTIType = 2;
pub const RTTIType_RTTI_ANIM: RTTIType = 3;
pub const RTTIType_RTTI_ANIMTYPE: RTTIType = 4;
pub const RTTIType_RTTI_BULLET: RTTIType = 5;
pub const RTTIType_RTTI_BULLETTYPE: RTTIType = 6;
pub const RTTIType_RTTI_BUILDING: RTTIType = 7;
pub const RTTIType_RTTI_BUILDINGTYPE: RTTIType = 8;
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
pub type BulletType = c_char;
pub const BulletType_BULLET_NONE: BulletType = -1;
pub const BulletType_BULLET_INVISIBLE: BulletType = 0;
pub const BulletType_BULLET_CANNON: BulletType = 1;
pub const BulletType_BULLET_ACK: BulletType = 2;
pub const BulletType_BULLET_TORPEDO: BulletType = 3;
pub const BulletType_BULLET_FROG: BulletType = 4;
pub const BulletType_BULLET_HEAT_SEEKER: BulletType = 5;
pub const BulletType_BULLET_LASER_GUIDED: BulletType = 6;
pub const BulletType_BULLET_LOBBED: BulletType = 7;
pub const BulletType_BULLET_BOMBLET: BulletType = 8;
pub const BulletType_BULLET_BALLISTIC: BulletType = 9;
pub const BulletType_BULLET_PARACHUTE: BulletType = 10;
pub const BulletType_BULLET_FIREBALL: BulletType = 11;
pub const BulletType_BULLET_DOG: BulletType = 12;
pub const BulletType_BULLET_CATAPULT: BulletType = 13;
pub const BulletType_BULLET_AAMISSILE: BulletType = 14;
pub const BulletType_BULLET_GPS_SATELLITE: BulletType = 15;
pub const BulletType_BULLET_NUKE_UP: BulletType = 16;
pub const BulletType_BULLET_NUKE_DOWN: BulletType = 17;
pub const BulletType_BULLET_COUNT: BulletType = 18;
pub const BulletType_BULLET_FIRST: BulletType = 0;
pub type WarheadType = c_char;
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
pub type AnimType = c_char;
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
pub type VocType = i32;
pub const VocType_VOC_NONE: VocType = 0;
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
pub type LayerType = c_char;
pub const LayerType_LAYER_NONE: LayerType = -1;
pub const LayerType_LAYER_SURFACE: LayerType = 0;
pub const LayerType_LAYER_GROUND: LayerType = 1;
pub const LayerType_LAYER_AIR: LayerType = 2;
pub const LayerType_LAYER_TOP: LayerType = 3;
pub const LayerType_LAYER_COUNT: LayerType = 4;
pub const LayerType_LAYER_FIRST: LayerType = 0;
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
pub type MarkType = u8;
pub const MarkType_MARK_UP: MarkType = 0;
pub const MarkType_MARK_DOWN: MarkType = 1;
pub const MarkType_MARK_CHANGE: MarkType = 2;
pub const MarkType_MARK_CHANGE_REDRAW: MarkType = 3;
pub const MarkType_MARK_OVERLAP_DOWN: MarkType = 4;
pub const MarkType_MARK_OVERLAP_UP: MarkType = 5;
pub type MoveType = u8;
pub const MoveType_MOVE_OK: MoveType = 0;
pub const MoveType_MOVE_CLOAK: MoveType = 1;
pub const MoveType_MOVE_MOVING_BLOCK: MoveType = 2;
pub const MoveType_MOVE_DESTROYABLE: MoveType = 3;
pub const MoveType_MOVE_TEMP: MoveType = 4;
pub const MoveType_MOVE_NO: MoveType = 5;
pub const MoveType_MOVE_COUNT: MoveType = 6;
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
pub const OverlayType_OVERLAY_GEMS1: OverlayType = 8;
pub const OverlayType_OVERLAY_GEMS2: OverlayType = 9;
pub const OverlayType_OVERLAY_GEMS3: OverlayType = 10;
pub const OverlayType_OVERLAY_GEMS4: OverlayType = 11;
pub const OverlayType_OVERLAY_V12: OverlayType = 12;
pub const OverlayType_OVERLAY_V13: OverlayType = 13;
pub const OverlayType_OVERLAY_V14: OverlayType = 14;
pub const OverlayType_OVERLAY_V15: OverlayType = 15;
pub const OverlayType_OVERLAY_V16: OverlayType = 16;
pub const OverlayType_OVERLAY_V17: OverlayType = 17;
pub const OverlayType_OVERLAY_V18: OverlayType = 18;
pub const OverlayType_OVERLAY_FLAG_SPOT: OverlayType = 19;
pub const OverlayType_OVERLAY_WOOD_CRATE: OverlayType = 20;
pub const OverlayType_OVERLAY_STEEL_CRATE: OverlayType = 21;
pub const OverlayType_OVERLAY_FENCE: OverlayType = 22;
pub const OverlayType_OVERLAY_WATER_CRATE: OverlayType = 23;
pub const OverlayType_OVERLAY_COUNT: OverlayType = 24;
pub const OverlayType_OVERLAY_FIRST: OverlayType = 0;
pub type ResultType = u8;
pub const ResultType_RESULT_NONE: ResultType = 0;
pub const ResultType_RESULT_LIGHT: ResultType = 1;
pub const ResultType_RESULT_HALF: ResultType = 2;
pub const ResultType_RESULT_MAJOR: ResultType = 3;
pub const ResultType_RESULT_DESTROYED: ResultType = 4;
pub type SpeedType = c_char;
pub const SpeedType_SPEED_NONE: SpeedType = -1;
pub const SpeedType_SPEED_FOOT: SpeedType = 0;
pub const SpeedType_SPEED_TRACK: SpeedType = 1;
pub const SpeedType_SPEED_WHEEL: SpeedType = 2;
pub const SpeedType_SPEED_WINGED: SpeedType = 3;
pub const SpeedType_SPEED_FLOAT: SpeedType = 4;
pub const SpeedType_SPEED_COUNT: SpeedType = 5;
pub const SpeedType_SPEED_FIRST: SpeedType = 0;
pub type PCPType = u8;
pub const PCPType_PCP_START: PCPType = 0;
pub const PCPType_PCP_END: PCPType = 1;
pub const PCPType_PCP_MOVE: PCPType = 2;
pub const PCPType_PCP_SCATTER: PCPType = 3;
pub type DoType = c_char;
pub const DoType_DO_NONE: DoType = -1;
pub const DoType_DO_IDLE: DoType = 0;
pub const DoType_DO_DOG_MAUL: DoType = 1;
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
pub unsafe fn operator_add_0(mut f1: FacingType, mut f2: FacingType) -> FacingType {
    return ((((f1 as i32) + (f2 as i32)) & (7)) as FacingType);
}
pub unsafe fn operator_add_1(mut f1: FacingType, mut f2: i32) -> FacingType {
    return ((((f1 as i32) + (f2)) & (7)) as FacingType);
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NoInitClass {}
impl NoInitClass {
    pub unsafe fn operator_call(this: *const Self) {}
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_2 {
    pub Lepton: u8,
    pub Cell: u8,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union LEPTON_COMPOSITE {
    pub Raw: u16,
    pub Sub: anon_2,
}
impl Default for LEPTON_COMPOSITE {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_3 {
    pub X: LEPTON_COMPOSITE,
    pub Y: LEPTON_COMPOSITE,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union COORD_COMPOSITE {
    pub Coord: u32,
    pub Sub: anon_3,
}
impl Default for COORD_COMPOSITE {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_4 {
    pub X: u32,
    pub Y: u32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union CELL_COMPOSITE {
    pub Cell: i16,
    pub Sub: anon_4,
}
impl Default for CELL_COMPOSITE {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_5 {
    pub Mantissa: u32,
    pub Exponent: u32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union TARGET_COMPOSITE {
    pub Target: i32,
    pub Sub: anon_5,
}
impl Default for TARGET_COMPOSITE {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
pub unsafe fn Build_Target_6(mut kind: RTTIType, mut value: i32) -> i32 {
    return ((((kind as u32) << (24)) | ((value as u32) & (16777215_u32))) as i32);
}
pub unsafe fn Target_Kind_7(mut a: i32) -> RTTIType {
    return ((((a as u32) >> (24)) & (255_u32)) as RTTIType);
}
pub unsafe fn Target_Value_8(mut a: i32) -> u32 {
    return ((a as u32) & (16777215_u32));
}
pub unsafe fn Is_Target_Cell_9(mut a: i32) -> bool {
    return (((unsafe { Target_Kind_7(a) }) as i32) == (RTTIType_RTTI_CELL as i32));
}
pub unsafe fn Is_Target_Infantry_10(mut a: i32) -> bool {
    return (((unsafe { Target_Kind_7(a) }) as i32) == (RTTIType_RTTI_INFANTRY as i32));
}
pub unsafe fn Is_Target_Vessel_11(mut a: i32) -> bool {
    return (((unsafe { Target_Kind_7(a) }) as i32) == (RTTIType_RTTI_VESSEL as i32));
}
pub unsafe fn Is_Target_Building_12(mut a: i32) -> bool {
    return (((unsafe { Target_Kind_7(a) }) as i32) == (RTTIType_RTTI_BUILDING as i32));
}
pub unsafe fn Is_Target_Aircraft_13(mut a: i32) -> bool {
    return (((unsafe { Target_Kind_7(a) }) as i32) == (RTTIType_RTTI_AIRCRAFT as i32));
}
pub unsafe fn Is_Target_Animation_14(mut a: i32) -> bool {
    return (((unsafe { Target_Kind_7(a) }) as i32) == (RTTIType_RTTI_ANIM as i32));
}
pub unsafe fn Is_Target_Object_15(mut a: i32) -> bool {
    return ((((((((unsafe { Target_Kind_7(a) }) as i32) == (RTTIType_RTTI_TERRAIN as i32))
        || (((unsafe { Target_Kind_7(a) }) as i32) == (RTTIType_RTTI_UNIT as i32)))
        || (((unsafe { Target_Kind_7(a) }) as i32) == (RTTIType_RTTI_VESSEL as i32)))
        || (((unsafe { Target_Kind_7(a) }) as i32) == (RTTIType_RTTI_INFANTRY as i32)))
        || (((unsafe { Target_Kind_7(a) }) as i32) == (RTTIType_RTTI_BUILDING as i32)))
        || (((unsafe { Target_Kind_7(a) }) as i32) == (RTTIType_RTTI_AIRCRAFT as i32)));
}
pub type anon_16 = u32;
pub const anon_16_DIR_MIN: anon_16 = 0;
pub const anon_16_DIR_N: anon_16 = 0;
pub const anon_16_DIR_NE: anon_16 = 32;
pub const anon_16_DIR_E: anon_16 = 64;
pub const anon_16_DIR_SE: anon_16 = 96;
pub const anon_16_DIR_S: anon_16 = 128;
pub const anon_16_DIR_SW: anon_16 = 160;
pub const anon_16_DIR_W: anon_16 = 192;
pub const anon_16_DIR_NW: anon_16 = 224;
pub const anon_16_DIR_MAX: anon_16 = 255;
pub unsafe fn min_17(mut value1: i32, mut value2: i32) -> i32 {
    if ((value1) < (value2)) {
        return (value1);
    }
    return (value2);
}
pub unsafe fn max_18(mut value1: i32, mut value2: i32) -> i32 {
    if ((value1) > (value2)) {
        return (value1);
    }
    return (value2);
}
pub unsafe fn stricmp_19(mut a: *const c_char, mut b: *const c_char) -> i32 {
    if ((a).is_null()) || ((b).is_null()) {
        return if ((a) == (b)) { 0 } else { 1 };
    }
    'loop_: while (((*a) as i32) != (('\0' as c_char) as i32))
        && (((*b) as i32) != (('\0' as c_char) as i32))
    {
        let mut ca: c_char = (*a);
        let mut cb: c_char = (*b);
        if ((ca as i32) >= (('A' as c_char) as i32))
            && ((ca as i32) <= (('Z' as c_char) as i32))
        {
            ca = (((ca as i32) + (32)) as c_char);
        }
        if ((cb as i32) >= (('A' as c_char) as i32))
            && ((cb as i32) <= (('Z' as c_char) as i32))
        {
            cb = (((cb as i32) + (32)) as c_char);
        }
        if ((ca as i32) != (cb as i32)) {
            return (((ca as u8) as i32) - ((cb as u8) as i32));
        }
        a.postfix_inc();
        b.postfix_inc();
    }
    return ((((*a) as u8) as i32) - (((*b) as u8) as i32));
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PRECISION_20_SyncCell<T>(T);
impl<T> std::ops::Deref for PRECISION_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PRECISION_20_SyncCell<T> {}
unsafe impl<T> Send for PRECISION_20_SyncCell<T> {}

unsafe fn __static_init_PRECISION_20() -> PRECISION_20_SyncCell<u32> {
    PRECISION_20_SyncCell(unsafe {  (((1) << (16)) as u32) 
    })
}

/// The static, initialised exactly once.
pub static PRECISION_20: std::sync::OnceLock<PRECISION_20_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PRECISION_20_get() -> &'static u32 {
    &PRECISION_20.get_or_init(|| unsafe { __static_init_PRECISION_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PRECISION_20_get_mut() -> &'static mut u32 {
    let cell = PRECISION_20.get_or_init(|| unsafe { __static_init_PRECISION_20() });
    &mut (*(cell as *const PRECISION_20_SyncCell<u32> as *mut PRECISION_20_SyncCell<u32>)).0
}
pub unsafe fn operator_mul_21(mut lvalue: i32, rvalue: *const fixed) -> i32 {
    return {
        let mut __tmp_0: fixed = std::mem::zeroed();
        ((unsafe {
            fixed::to_u32(
                &(unsafe {
                    fixed::operator_mul(
                        &(*{
                            fixed::construct_1(&raw mut __tmp_0, lvalue);
                            &mut __tmp_0
                        }),
                        rvalue,
                    )
                }),
            )
        }) as i32)
    };
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fixed {
    pub Raw: u32,
}
impl fixed {
    pub unsafe fn construct_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).Raw).write((((value as u16) as u32) << (16)));
    }
    pub unsafe fn construct_2(this: *mut Self, mut numerator: i32, mut denominator: i32) {
        (&raw mut (*this).Raw).write(0_u32);
        if ((denominator) != (0)) {
            (*this).Raw = ((((numerator as u64).wrapping_mul(
                ((*PRECISION_20_get_mut()) as u64),
            ))
            .wrapping_div(((denominator as u32) as u64))) as u32);
        }
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (((((*this).Raw as u64).wrapping_add(
            (((*PRECISION_20_get_mut()) >> (1)) as u64),
        ))
        .wrapping_div(((*PRECISION_20_get_mut()) as u64)))
            as u32);
    }
    pub unsafe fn operator_mul_assign(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        (*this).Raw = (((((*this).Raw as u64).wrapping_mul(((*rvalue).Raw as u64)))
            .wrapping_div(((*PRECISION_20_get_mut()) as u64)))
            as u32);
        return &mut (*this);
    }
    pub unsafe fn operator_add_assign(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        (*this).Raw = ((*this).Raw).wrapping_add((*rvalue).Raw);
        return &mut (*this);
    }
    pub unsafe fn operator_sub_assign(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        (*this).Raw = ((*this).Raw).wrapping_sub((*rvalue).Raw);
        return &mut (*this);
    }
    pub unsafe fn operator_ge_8(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Raw)
            >= ((rvalue as u32)
                .wrapping_mul((*PRECISION_20_get_mut()))));
    }
    pub unsafe fn operator_ge_9(this: *const Self, rvalue: *const fixed) -> bool {
        return (((*this).Raw) >= ((*rvalue).Raw));
    }
    /// `fixed(*this) *= rvalue`, on a copy.
    pub unsafe fn operator_mul(this: *const Self, rvalue: *const fixed) -> fixed {
        let mut copy: fixed = *this;
        fixed::operator_mul_assign(&mut copy, rvalue);
        return copy;
    }
}
impl Default for fixed {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: fixed = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_AnimTypeClass_ {
    pub Ptr: *mut AnimTypeClass,
}
impl CCPtr_AnimTypeClass_ {
pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Ptr).write(std::ptr::null_mut());
    }
pub unsafe fn operator_deref(this: *const Self) -> *mut AnimTypeClass {
        return &mut (*(*this).Ptr);
    }
pub unsafe fn operator_arrow(this: *const Self) -> *mut AnimTypeClass {
        return ((*this).Ptr);
    }
pub unsafe fn operator_assign_10(
        this: *mut Self,
        mut ptr: *mut AnimTypeClass,
    ) -> *mut CCPtr_AnimTypeClass_ {
        (*this).Ptr = ptr;
        return &mut (*this);
    }
pub unsafe fn construct_2(this: *mut Self, mut ptr: *mut AnimTypeClass) {
        (&raw mut (*this).Ptr).write(ptr);
    }
}
pub unsafe fn Coord_X_22(mut coord: u32) -> u16 {
    return (((coord) & (65535_u32)) as u16);
}
pub unsafe fn Coord_Y_23(mut coord: u32) -> u16 {
    return (((coord) >> (16)) as u16);
}
pub unsafe fn Cell_X_24(mut cell: i16) -> i32 {
    return ((((cell as u16) as u32) & (127_u32)) as i32);
}
pub unsafe fn Cell_Y_25(mut cell: i16) -> i32 {
    return (((((cell as u16) as u32) >> (7)) & (127_u32)) as i32);
}
pub unsafe fn XY_Coord_26(mut x: u16, mut y: u16) -> u32 {
    return ((x as u32) | ((y as u32) << (16)));
}
pub unsafe fn Pixel_To_Lepton_27(mut pixel: i32) -> u16 {
    return (((pixel) * ((256) / (24))) as u16);
}
pub unsafe fn XYP_COORD_28(mut x: i32, mut y: i32) -> u32 {
    return (unsafe {
        let _x: u16 = (unsafe { Pixel_To_Lepton_27(x) });
        let _y: u16 = (unsafe { Pixel_To_Lepton_27(y) });
        XY_Coord_26(_x, _y)
    });
}
pub unsafe fn XY_Cell_29(mut x: i32, mut y: i32) -> i16 {
    return ((((x as u32) & (127_u32)) | (((y as u32) & (127_u32)) << (7))) as i16);
}
pub unsafe fn Cell_Coord_30(mut cell: i16) -> u32 {
    let mut cx: u32 = ((unsafe { Cell_X_24(cell) }) as u32);
    let mut cy: u32 = ((unsafe { Cell_Y_25(cell) }) as u32);
    return ((((cx) << (8)) | (((256) / (2)) as u32))
        | ((((cy) << (8)) | (((256) / (2)) as u32)) << (16)));
}
pub unsafe fn Lepton_To_Pixel_31(mut lepton: u16) -> i32 {
    return ((((((lepton as i16) as i32) * (24)) + ((256) / (2)))
        - (if ((lepton as i32) < (0)) {
            ((256) - (1))
        } else {
            0
        }))
        / (256));
}
pub unsafe fn Coord_Snap_32(mut coord: u32) -> u32 {
    return (((coord) & (4278255360_u32))
        | ((((256) / (2)) as u32) | ((((256) / (2)) as u32) << (16))));
}
pub unsafe fn Coord_Fraction_33(mut coord: u32) -> u32 {
    return ((coord) & (16711935_u32));
}
pub unsafe fn Coord_Add_34(mut coord1: u32, mut coord2: u32) -> u32 {
    let mut x: u32 = ((((((unsafe { Coord_X_22(coord1) }) as i16) as i32)
        + (((unsafe { Coord_X_22(coord2) }) as i16) as i32)) as u16) as u32);
    let mut y: u32 = ((((((unsafe { Coord_Y_23(coord1) }) as i16) as i32)
        + (((unsafe { Coord_Y_23(coord2) }) as i16) as i32)) as u16) as u32);
    return (((x) | ((y) << (16))) as u32);
}
pub unsafe fn Coord_Sub_35(mut coord1: u32, mut coord2: u32) -> u32 {
    let mut x: u32 = ((((((unsafe { Coord_X_22(coord1) }) as i16) as i32)
        - (((unsafe { Coord_X_22(coord2) }) as i16) as i32)) as u16) as u32);
    let mut y: u32 = ((((((unsafe { Coord_Y_23(coord1) }) as i16) as i32)
        - (((unsafe { Coord_Y_23(coord2) }) as i16) as i32)) as u16) as u32);
    return (((x) | ((y) << (16))) as u32);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AdjacentCell_36_SyncCell<T>(T);
impl<T> std::ops::Deref for AdjacentCell_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AdjacentCell_36_SyncCell<T> {}
unsafe impl<T> Send for AdjacentCell_36_SyncCell<T> {}

unsafe fn __static_init_AdjacentCell_36() -> AdjacentCell_36_SyncCell<[i16; 8]> {
    AdjacentCell_36_SyncCell(unsafe { 
        [
            (-(128) as i16),
            (-((128) - (1)) as i16),
            1_i16,
            (((128) + (1)) as i16),
            128_i16,
            (((128) - (1)) as i16),
            (-1_i32 as i16),
            (-((128) + (1)) as i16),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static AdjacentCell_36: std::sync::OnceLock<AdjacentCell_36_SyncCell<[i16; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AdjacentCell_36_get() -> &'static [i16; 8] {
    &AdjacentCell_36.get_or_init(|| unsafe { __static_init_AdjacentCell_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AdjacentCell_36_get_mut() -> &'static mut [i16; 8] {
    let cell = AdjacentCell_36.get_or_init(|| unsafe { __static_init_AdjacentCell_36() });
    &mut (*(cell as *const AdjacentCell_36_SyncCell<[i16; 8]> as *mut AdjacentCell_36_SyncCell<[i16; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AdjacentCoord_37_SyncCell<T>(T);
impl<T> std::ops::Deref for AdjacentCoord_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AdjacentCoord_37_SyncCell<T> {}
unsafe impl<T> Send for AdjacentCoord_37_SyncCell<T> {}

unsafe fn __static_init_AdjacentCoord_37() -> AdjacentCoord_37_SyncCell<[u32; 8]> {
    AdjacentCoord_37_SyncCell(unsafe { 
        [
            4278190080_u32,
            4278190336_u32,
            256_u32,
            16777472_u32,
            16777216_u32,
            16842496_u32,
            65280_u32,
            4278255360_u32,
        ]
    
    })
}

/// The static, initialised exactly once.
pub static AdjacentCoord_37: std::sync::OnceLock<AdjacentCoord_37_SyncCell<[u32; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AdjacentCoord_37_get() -> &'static [u32; 8] {
    &AdjacentCoord_37.get_or_init(|| unsafe { __static_init_AdjacentCoord_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AdjacentCoord_37_get_mut() -> &'static mut [u32; 8] {
    let cell = AdjacentCoord_37.get_or_init(|| unsafe { __static_init_AdjacentCoord_37() });
    &mut (*(cell as *const AdjacentCoord_37_SyncCell<[u32; 8]> as *mut AdjacentCoord_37_SyncCell<[u32; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Facing32Table_38_SyncCell<T>(T);
impl<T> std::ops::Deref for Facing32Table_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Facing32Table_38_SyncCell<T> {}
unsafe impl<T> Send for Facing32Table_38_SyncCell<T> {}

unsafe fn __static_init_Facing32Table_38() -> Facing32Table_38_SyncCell<[u8; 256]> {
    Facing32Table_38_SyncCell(unsafe { 
        [
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
            2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8,
            3_u8, 3_u8, 3_u8, 3_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 5_u8, 5_u8, 5_u8, 5_u8,
            5_u8, 5_u8, 5_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 7_u8, 7_u8, 7_u8, 7_u8,
            7_u8, 7_u8, 7_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 9_u8, 9_u8, 9_u8, 9_u8,
            9_u8, 9_u8, 9_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 11_u8, 11_u8, 11_u8,
            11_u8, 11_u8, 11_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 13_u8,
            13_u8, 13_u8, 13_u8, 13_u8, 13_u8, 13_u8, 13_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8,
            14_u8, 14_u8, 14_u8, 14_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8,
            15_u8, 16_u8, 16_u8, 16_u8, 16_u8, 16_u8, 16_u8, 16_u8, 16_u8, 16_u8, 16_u8, 16_u8,
            17_u8, 17_u8, 17_u8, 17_u8, 17_u8, 17_u8, 17_u8, 17_u8, 17_u8, 18_u8, 18_u8, 18_u8,
            18_u8, 18_u8, 18_u8, 18_u8, 18_u8, 18_u8, 19_u8, 19_u8, 19_u8, 19_u8, 19_u8, 19_u8,
            19_u8, 19_u8, 19_u8, 19_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 21_u8, 21_u8,
            21_u8, 21_u8, 21_u8, 22_u8, 22_u8, 22_u8, 22_u8, 22_u8, 22_u8, 23_u8, 23_u8, 23_u8,
            23_u8, 23_u8, 23_u8, 23_u8, 24_u8, 24_u8, 24_u8, 24_u8, 24_u8, 24_u8, 24_u8, 25_u8,
            25_u8, 25_u8, 25_u8, 25_u8, 25_u8, 26_u8, 26_u8, 26_u8, 26_u8, 26_u8, 26_u8, 27_u8,
            27_u8, 27_u8, 27_u8, 27_u8, 27_u8, 27_u8, 28_u8, 28_u8, 28_u8, 28_u8, 28_u8, 28_u8,
            28_u8, 28_u8, 29_u8, 29_u8, 29_u8, 29_u8, 29_u8, 29_u8, 29_u8, 29_u8, 30_u8, 30_u8,
            30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 31_u8, 31_u8, 31_u8, 31_u8, 31_u8,
            31_u8, 31_u8, 31_u8, 31_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8,
        ]
    
    })
}

/// The static, initialised exactly once.
pub static Facing32Table_38: std::sync::OnceLock<Facing32Table_38_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Facing32Table_38_get() -> &'static [u8; 256] {
    &Facing32Table_38.get_or_init(|| unsafe { __static_init_Facing32Table_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Facing32Table_38_get_mut() -> &'static mut [u8; 256] {
    let cell = Facing32Table_38.get_or_init(|| unsafe { __static_init_Facing32Table_38() });
    &mut (*(cell as *const Facing32Table_38_SyncCell<[u8; 256]> as *mut Facing32Table_38_SyncCell<[u8; 256]>)).0
}
pub unsafe fn Dir_To_32_39(mut facing: u8) -> i32 {
    return ((*Facing32Table_38_get_mut())[(facing) as usize]
        as i32);
}
pub unsafe fn Dir_Facing_40(mut dir: u8) -> i32 {
    return (((dir as i32) >> (5)) & (7));
}
pub unsafe fn Desired_Facing8_41(mut x1: i32, mut y1: i32, mut x2: i32, mut y2: i32) -> u8 {
    let mut index: i32 = 0;
    let mut xdiff: i32 = ((x2) - (x1));
    if ((xdiff) < (0)) {
        index |= 192;
        xdiff = -xdiff;
    }
    let mut ydiff: i32 = ((y1) - (y2));
    if ((ydiff) < (0)) {
        index ^= 64;
        ydiff = -ydiff;
    }
    let mut bigger: u32 = 0_u32;
    let mut smaller: u32 = 0_u32;
    if ((xdiff) < (ydiff)) {
        smaller = (xdiff as u32);
        bigger = (ydiff as u32);
    } else {
        smaller = (ydiff as u32);
        bigger = (xdiff as u32);
    }
    if ((((bigger).wrapping_add(1_u32)).wrapping_div(2_u32)) <= (smaller)) {
        index += 32;
        return (index as u8);
    }
    let mut adder: i32 = ((index) & (64));
    if ((xdiff as u32) == (bigger)) {
        adder ^= 64;
    }
    index += adder;
    return (index as u8);
}
pub unsafe fn Desired_Facing256_42(
    mut srcx: i32,
    mut srcy: i32,
    mut dstx: i32,
    mut dsty: i32,
) -> u8 {
    let mut composite: i32 = 0;
    let mut xdiff: i32 = ((dstx) - (srcx));
    if ((xdiff) < (0)) {
        composite |= 192;
        xdiff = -xdiff;
    }
    let mut ydiff: i32 = ((srcy) - (dsty));
    if ((ydiff) < (0)) {
        composite ^= 64;
        ydiff = -ydiff;
    }
    if ((xdiff) == (0)) && ((ydiff) == (0)) {
        return (255_u8);
    }
    let mut bigger: u32 = 0_u32;
    let mut smaller: u32 = 0_u32;
    if ((xdiff) < (ydiff)) {
        smaller = (xdiff as u32);
        bigger = (ydiff as u32);
    } else {
        smaller = (ydiff as u32);
        bigger = (xdiff as u32);
    }
    let mut frac: i32 = ((((smaller).wrapping_mul((32_u32 as u32))).wrapping_div(bigger)) as i32);
    let mut adder: i32 = ((composite) & (64));
    if ((xdiff) > (ydiff)) {
        adder ^= 64;
    }
    if (adder != 0) {
        frac = (((adder) - (frac)) - (1));
    }
    composite += frac;
    return (((composite) & (255)) as u8);
}
pub unsafe fn Direction256_43(mut coord1: u32, mut coord2: u32) -> u8 {
    return (unsafe {
        let _srcx: i32 = ((unsafe { Coord_X_22(coord1) }) as i32);
        let _srcy: i32 = ((unsafe { Coord_Y_23(coord1) }) as i32);
        let _dstx: i32 = ((unsafe { Coord_X_22(coord2) }) as i32);
        let _dsty: i32 = ((unsafe { Coord_Y_23(coord2) }) as i32);
        Desired_Facing256_42(_srcx, _srcy, _dstx, _dsty)
    });
}
pub unsafe fn Direction_44(mut coord1: u32, mut coord2: u32) -> u8 {
    return (unsafe {
        let _srcx: i32 = ((unsafe { Coord_X_22(coord1) }) as i32);
        let _srcy: i32 = ((unsafe { Coord_Y_23(coord1) }) as i32);
        let _dstx: i32 = ((unsafe { Coord_X_22(coord2) }) as i32);
        let _dsty: i32 = ((unsafe { Coord_Y_23(coord2) }) as i32);
        Desired_Facing256_42(_srcx, _srcy, _dstx, _dsty)
    });
}
pub unsafe fn Direction_45(mut cell1: i16, mut cell2: i16) -> u8 {
    return (unsafe {
        let _x1: i32 = (unsafe { Cell_X_24(cell1) });
        let _y1: i32 = (unsafe { Cell_Y_25(cell1) });
        let _x2: i32 = (unsafe { Cell_X_24(cell2) });
        let _y2: i32 = (unsafe { Cell_Y_25(cell2) });
        Desired_Facing8_41(_x1, _y1, _x2, _y2)
    });
}
pub unsafe fn Adjacent_Cell_46(mut coord: u32, mut dir: FacingType) -> u32 {
    return (unsafe {
        Coord_Snap_32(
            (unsafe {
                Coord_Add_34(
                    (*AdjacentCoord_37_get_mut())
                        [((dir as i32) & (7)) as usize],
                    coord,
                )
            }),
        )
    });
}
pub unsafe fn Adjacent_Cell_47(mut coord: u32, mut dir: u8) -> u32 {
    return (unsafe { Adjacent_Cell_46(coord, ((unsafe { Dir_Facing_40(dir) }) as FacingType)) });
}
pub unsafe fn Adjacent_Cell_48(mut cell: i16, mut dir: FacingType) -> i16 {
    return (((cell as i32)
        + ((*AdjacentCell_36_get_mut())[(dir) as usize]
            as i32)) as i16);
}
pub unsafe fn Coord_Cell_49(mut coord: u32) -> i16 {
    let mut cx: u32 = (((coord) >> (8)) & (255_u32));
    let mut cy: u32 = (((coord) >> (24)) & (255_u32));
    return ((((cx) & (127_u32)) | (((cy) & (127_u32)) << (7))) as i16);
}
pub unsafe fn Distance_50(mut coord1: u32, mut coord2: u32) -> i32 {
    let mut diff1: i32 = 0_i32;
    let mut diff2: i32 = 0_i32;
    diff1 = (((unsafe { Coord_Y_23(coord1) }) as i32) - ((unsafe { Coord_Y_23(coord2) }) as i32));
    if ((diff1) < (0)) {
        diff1 = -diff1;
    }
    diff2 = (((unsafe { Coord_X_22(coord1) }) as i32) - ((unsafe { Coord_X_22(coord2) }) as i32));
    if ((diff2) < (0)) {
        diff2 = -diff2;
    }
    if ((diff1) > (diff2)) {
        return (((diff1 as u32).wrapping_add(((diff2 as u32).wrapping_div(2_u32)))) as i32);
    }
    return (((diff2 as u32).wrapping_add(((diff1 as u32).wrapping_div(2_u32)))) as i32);
}
pub unsafe fn Random_Pick_52(mut low: i32, mut high: i32) -> i32 {
    (*RandomPickCalls_51_get_mut()).postfix_inc();
    return (low);
}
pub unsafe fn Random_Pick_53(mut low: SmudgeType, mut high: SmudgeType) -> SmudgeType {
    (*RandomPickCalls_51_get_mut()).postfix_inc();
    return (low);
}
pub unsafe fn calcx_54(mut param1: i16, mut distance: i16) -> i32 {
    let mut ax: u32 = ((param1 as u16) as u32);
    let mut prod: u32 = ((param1 as i32) as u32).wrapping_mul(((distance as i32) as u32));
    let mut dx: u32 = (((prod) >> (16)) & (65535_u32));
    let mut cf: u32 = (((prod) & (65535_u32)) >> (15));
    ax = (((prod) << (1)) & (65535_u32));
    dx = ((((dx) << (1)) | (cf)) & (65535_u32));
    ax = (((((dx) & (255_u32)) << (8)) | (((ax) >> (8)) & (255_u32))) & (65535_u32));
    let mut result: i32 = (ax as i32);
    return (result);
}
pub unsafe fn calcy_55(mut param1: i16, mut distance: i16) -> i32 {
    let mut ax: u32 = ((param1 as u16) as u32);
    let mut prod: u32 = ((param1 as i32) as u32).wrapping_mul(((distance as i32) as u32));
    let mut dx: u32 = (((prod) >> (16)) & (65535_u32));
    let mut cf: u32 = (((prod) & (65535_u32)) >> (15));
    ax = (((prod) << (1)) & (65535_u32));
    dx = ((((dx) << (1)) | (cf)) & (65535_u32));
    ax = (((((dx) & (255_u32)) << (8)) | (((ax) >> (8)) & (255_u32))) & (65535_u32));
    let mut result: i32 = (ax as i32);
    result = -result;
    return (result);
}
pub unsafe fn Move_Point_56(mut x: *mut i16, mut y: *mut i16, mut dir: u8, mut distance: u16) {
    distance = distance;
    {
        let mut __tmp_1 = (unsafe {
            calcx_54(
                ((*(*_cos_table_59_get_mut())
                    .offset((dir) as isize)) as i16),
                (distance as i16),
            )
        });
        (*x) = (((*x) as i32) + __tmp_1) as i16
    };
    {
        let mut __tmp_2 = (unsafe {
            calcy_55(
                ((*(*_sin_table_60_get_mut())
                    .offset((dir) as isize)) as i16),
                (distance as i16),
            )
        });
        (*y) = (((*y) as i32) + __tmp_2) as i16
    };
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CosTable_57_SyncCell<T>(T);
impl<T> std::ops::Deref for CosTable_57_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CosTable_57_SyncCell<T> {}
unsafe impl<T> Send for CosTable_57_SyncCell<T> {}

unsafe fn __static_init_CosTable_57() -> CosTable_57_SyncCell<[u8; 256]> {
    CosTable_57_SyncCell(unsafe { 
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
pub static CosTable_57: std::sync::OnceLock<CosTable_57_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CosTable_57_get() -> &'static [u8; 256] {
    &CosTable_57.get_or_init(|| unsafe { __static_init_CosTable_57() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CosTable_57_get_mut() -> &'static mut [u8; 256] {
    let cell = CosTable_57.get_or_init(|| unsafe { __static_init_CosTable_57() });
    &mut (*(cell as *const CosTable_57_SyncCell<[u8; 256]> as *mut CosTable_57_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SinTable_58_SyncCell<T>(T);
impl<T> std::ops::Deref for SinTable_58_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SinTable_58_SyncCell<T> {}
unsafe impl<T> Send for SinTable_58_SyncCell<T> {}

unsafe fn __static_init_SinTable_58() -> SinTable_58_SyncCell<[u8; 256]> {
    SinTable_58_SyncCell(unsafe { 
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
pub static SinTable_58: std::sync::OnceLock<SinTable_58_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SinTable_58_get() -> &'static [u8; 256] {
    &SinTable_58.get_or_init(|| unsafe { __static_init_SinTable_58() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SinTable_58_get_mut() -> &'static mut [u8; 256] {
    let cell = SinTable_58.get_or_init(|| unsafe { __static_init_SinTable_58() });
    &mut (*(cell as *const SinTable_58_SyncCell<[u8; 256]> as *mut SinTable_58_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _cos_table_59_SyncCell<T>(T);
impl<T> std::ops::Deref for _cos_table_59_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _cos_table_59_SyncCell<T> {}
unsafe impl<T> Send for _cos_table_59_SyncCell<T> {}

unsafe fn __static_init__cos_table_59() -> _cos_table_59_SyncCell<*const c_char> {
    _cos_table_59_SyncCell(unsafe { 
        ((&(*CosTable_57_get_mut())[(0) as usize] as *const u8)
            as *const u8 as *mut c_char)
            .cast_const()
    
    })
}

/// The static, initialised exactly once.
pub static _cos_table_59: std::sync::OnceLock<_cos_table_59_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _cos_table_59_get() -> &'static *const c_char {
    &_cos_table_59.get_or_init(|| unsafe { __static_init__cos_table_59() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _cos_table_59_get_mut() -> &'static mut *const c_char {
    let cell = _cos_table_59.get_or_init(|| unsafe { __static_init__cos_table_59() });
    &mut (*(cell as *const _cos_table_59_SyncCell<*const c_char> as *mut _cos_table_59_SyncCell<*const c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _sin_table_60_SyncCell<T>(T);
impl<T> std::ops::Deref for _sin_table_60_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _sin_table_60_SyncCell<T> {}
unsafe impl<T> Send for _sin_table_60_SyncCell<T> {}

unsafe fn __static_init__sin_table_60() -> _sin_table_60_SyncCell<*const c_char> {
    _sin_table_60_SyncCell(unsafe { 
        ((&(*SinTable_58_get_mut())[(0) as usize] as *const u8)
            as *const u8 as *mut c_char)
            .cast_const()
    
    })
}

/// The static, initialised exactly once.
pub static _sin_table_60: std::sync::OnceLock<_sin_table_60_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _sin_table_60_get() -> &'static *const c_char {
    &_sin_table_60.get_or_init(|| unsafe { __static_init__sin_table_60() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _sin_table_60_get_mut() -> &'static mut *const c_char {
    let cell = _sin_table_60.get_or_init(|| unsafe { __static_init__sin_table_60() });
    &mut (*(cell as *const _sin_table_60_SyncCell<*const c_char> as *mut _sin_table_60_SyncCell<*const c_char>)).0
}
pub unsafe fn Coord_Move_61(mut start: u32, mut dir: u8, mut distance: u16) -> u32 {
    (unsafe {
        let _x: *mut i16 = &mut (*((&mut start as *mut u32) as *mut i16));
        let _y: *mut i16 = &mut (*(((&mut start as *mut u32) as *mut i16).offset((1) as isize)));
        Move_Point_56(_x, _y, dir, distance)
    });
    return (start);
}
pub unsafe fn Coord_Scatter_62(mut coord: u32, mut distance: u32, mut lock: bool) -> u32 {
    let mut newcoord: u32 = 0_u32;
    newcoord = (unsafe {
        Coord_Move_61(
            coord,
            ((unsafe { Random_Pick_52((anon_16_DIR_N as i32), (anon_16_DIR_MAX as i32)) }) as u8),
            (distance as u16),
        )
    });
    if (((newcoord) & (2147516416_u32)) != 0) {
        newcoord = coord;
    }
    if lock {
        newcoord = (unsafe { Coord_Snap_32(newcoord) });
    }
    return (newcoord);
}
pub unsafe fn Coord_XLepton_63(mut coord: u32) -> u16 {
    return (((coord) & (255_u32)) as u16);
}
pub unsafe fn Coord_YLepton_64(mut coord: u32) -> u16 {
    return ((((coord) >> (16)) & (255_u32)) as u16);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Pixel2Lepton_65_SyncCell<T>(T);
impl<T> std::ops::Deref for Pixel2Lepton_65_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Pixel2Lepton_65_SyncCell<T> {}
unsafe impl<T> Send for Pixel2Lepton_65_SyncCell<T> {}

unsafe fn __static_init_Pixel2Lepton_65() -> Pixel2Lepton_65_SyncCell<[u8; 24]> {
    Pixel2Lepton_65_SyncCell(unsafe { 
        [
            0_u8, 11_u8, 21_u8, 32_u8, 43_u8, 53_u8, 64_u8, 75_u8, 85_u8, 96_u8, 107_u8, 117_u8,
            128_u8, 139_u8, 149_u8, 160_u8, 171_u8, 181_u8, 192_u8, 203_u8, 213_u8, 224_u8, 235_u8,
            245_u8,
        ]
    
    })
}

/// The static, initialised exactly once.
pub static Pixel2Lepton_65: std::sync::OnceLock<Pixel2Lepton_65_SyncCell<[u8; 24]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Pixel2Lepton_65_get() -> &'static [u8; 24] {
    &Pixel2Lepton_65.get_or_init(|| unsafe { __static_init_Pixel2Lepton_65() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Pixel2Lepton_65_get_mut() -> &'static mut [u8; 24] {
    let cell = Pixel2Lepton_65.get_or_init(|| unsafe { __static_init_Pixel2Lepton_65() });
    &mut (*(cell as *const Pixel2Lepton_65_SyncCell<[u8; 24]> as *mut Pixel2Lepton_65_SyncCell<[u8; 24]>)).0
}
pub unsafe fn Coord_Spillage_List_66(mut coord: u32, mut maxsize: i32) -> *const i16 {
    let mut index: i32 = 0;
    let mut x: i32 = 0_i32;
    let mut y: i32 = 0_i32;
    if ((maxsize) > ((24) * (2))) {
        return (&(*_gigundo_70_get_mut())[(0) as usize]
            as *const i16);
    }
    if ((maxsize) > (24)) {
        maxsize = ((unsafe { min_17(maxsize, ((24) * (2))) }) / (2));
        x = (((24) * ((unsafe { Coord_XLepton_63(coord) }) as i32)) / (256));
        y = (((24) * ((unsafe { Coord_YLepton_64(coord) }) as i32)) / (256));
        let mut left: i32 = ((x) - (maxsize));
        let mut right: i32 = ((x) + (maxsize));
        let mut top: i32 = ((y) - (maxsize));
        let mut bottom: i32 = ((y) + (maxsize));
        (*_manual_68_get_mut())
            [(index.postfix_inc()) as usize] = 0_i16;
        if ((left) < (0)) {
            (*_manual_68_get_mut())
                [(index.postfix_inc()) as usize] = (-1_i32 as i16);
        }
        if ((right) >= (24)) {
            (*_manual_68_get_mut())
                [(index.postfix_inc()) as usize] = 1_i16;
        }
        if ((top) < (0)) {
            (*_manual_68_get_mut())
                [(index.postfix_inc()) as usize] = (-128_i32 as i16);
        }
        if ((bottom) >= (24)) {
            (*_manual_68_get_mut())
                [(index.postfix_inc()) as usize] = 128_i16;
        }
        if ((left) < (0)) && ((top) < (0)) {
            (*_manual_68_get_mut())
                [(index.postfix_inc()) as usize] = (-((128) + (1)) as i16);
        }
        if ((right) >= (24)) && ((bottom) >= (24)) {
            (*_manual_68_get_mut())
                [(index.postfix_inc()) as usize] = (((128) + (1)) as i16);
        }
        if ((left) < (0)) && ((bottom) >= (24)) {
            (*_manual_68_get_mut())
                [(index.postfix_inc()) as usize] = (((128) - (1)) as i16);
        }
        if ((right) >= (24)) && ((top) < (0)) {
            (*_manual_68_get_mut())
                [(index.postfix_inc()) as usize] = (-((128) - (1)) as i16);
        }
        (*_manual_68_get_mut())[(index) as usize] = 32767_i16;
        return (&mut (*_manual_68_get_mut())[(0) as usize]
            as *mut i16)
            .cast_const();
    }
    let mut posval: i32 = ((*Pixel2Lepton_65_get_mut())
        [(((24) - (maxsize)) / (2)) as usize] as i32);
    x = (((unsafe { Coord_XLepton_63(coord) }) as i32) - (128));
    y = (((unsafe { Coord_YLepton_64(coord) }) as i32) - (128));
    if ((y) > (posval)) {
        index |= 8;
    }
    if ((y) < (-posval)) {
        index |= 4;
    }
    if ((x) > (posval)) {
        index |= 2;
    }
    if ((x) < (-posval)) {
        index |= 1;
    }
    return (&(*_MoveSpillage_67_get_mut())
        [((*_SpillTable_69_get_mut())[(index) as usize])
            as usize][(0) as usize] as *const i16);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _MoveSpillage_67_SyncCell<T>(T);
impl<T> std::ops::Deref for _MoveSpillage_67_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _MoveSpillage_67_SyncCell<T> {}
unsafe impl<T> Send for _MoveSpillage_67_SyncCell<T> {}

unsafe fn __static_init__MoveSpillage_67() -> _MoveSpillage_67_SyncCell<[[i16; 5]; 9]> {
    _MoveSpillage_67_SyncCell(unsafe { 
        [
            [0_i16, (-128_i32 as i16), 32767_i16, 0_i16, 0_i16],
            [
                0_i16,
                (-128_i32 as i16),
                1_i16,
                (-((128) - (1)) as i16),
                32767_i16,
            ],
            [0_i16, 1_i16, 32767_i16, 0_i16, 0_i16],
            [0_i16, 1_i16, 128_i16, (((128) + (1)) as i16), 32767_i16],
            [0_i16, 128_i16, 32767_i16, 0_i16, 0_i16],
            [
                0_i16,
                (-1_i32 as i16),
                128_i16,
                (((128) - (1)) as i16),
                32767_i16,
            ],
            [0_i16, (-1_i32 as i16), 32767_i16, 0_i16, 0_i16],
            [
                0_i16,
                (-1_i32 as i16),
                (-128_i32 as i16),
                (-((128) + (1)) as i16),
                32767_i16,
            ],
            [0_i16, 32767_i16, 0_i16, 0_i16, 0_i16],
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _MoveSpillage_67: std::sync::OnceLock<_MoveSpillage_67_SyncCell<[[i16; 5]; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _MoveSpillage_67_get() -> &'static [[i16; 5]; 9] {
    &_MoveSpillage_67.get_or_init(|| unsafe { __static_init__MoveSpillage_67() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _MoveSpillage_67_get_mut() -> &'static mut [[i16; 5]; 9] {
    let cell = _MoveSpillage_67.get_or_init(|| unsafe { __static_init__MoveSpillage_67() });
    &mut (*(cell as *const _MoveSpillage_67_SyncCell<[[i16; 5]; 9]> as *mut _MoveSpillage_67_SyncCell<[[i16; 5]; 9]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _manual_68_SyncCell<T>(T);
impl<T> std::ops::Deref for _manual_68_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _manual_68_SyncCell<T> {}
unsafe impl<T> Send for _manual_68_SyncCell<T> {}

unsafe fn __static_init__manual_68() -> _manual_68_SyncCell<[i16; 10]> {
    _manual_68_SyncCell(unsafe {  [0_i16; 10] 
    })
}

/// The static, initialised exactly once.
pub static _manual_68: std::sync::OnceLock<_manual_68_SyncCell<[i16; 10]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _manual_68_get() -> &'static [i16; 10] {
    &_manual_68.get_or_init(|| unsafe { __static_init__manual_68() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _manual_68_get_mut() -> &'static mut [i16; 10] {
    let cell = _manual_68.get_or_init(|| unsafe { __static_init__manual_68() });
    &mut (*(cell as *const _manual_68_SyncCell<[i16; 10]> as *mut _manual_68_SyncCell<[i16; 10]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _SpillTable_69_SyncCell<T>(T);
impl<T> std::ops::Deref for _SpillTable_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _SpillTable_69_SyncCell<T> {}
unsafe impl<T> Send for _SpillTable_69_SyncCell<T> {}

unsafe fn __static_init__SpillTable_69() -> _SpillTable_69_SyncCell<[i8; 16]> {
    _SpillTable_69_SyncCell(unsafe { 
    [
        8_i8,
        6_i8,
        2_i8,
        (-1_i32 as i8),
        0_i8,
        7_i8,
        1_i8,
        (-1_i32 as i8),
        4_i8,
        5_i8,
        3_i8,
        (-1_i32 as i8),
        (-1_i32 as i8),
        (-1_i32 as i8),
        (-1_i32 as i8),
        (-1_i32 as i8),
    ]

    })
}

/// The static, initialised exactly once.
pub static _SpillTable_69: std::sync::OnceLock<_SpillTable_69_SyncCell<[i8; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _SpillTable_69_get() -> &'static [i8; 16] {
    &_SpillTable_69.get_or_init(|| unsafe { __static_init__SpillTable_69() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _SpillTable_69_get_mut() -> &'static mut [i8; 16] {
    let cell = _SpillTable_69.get_or_init(|| unsafe { __static_init__SpillTable_69() });
    &mut (*(cell as *const _SpillTable_69_SyncCell<[i8; 16]> as *mut _SpillTable_69_SyncCell<[i8; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _gigundo_70_SyncCell<T>(T);
impl<T> std::ops::Deref for _gigundo_70_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _gigundo_70_SyncCell<T> {}
unsafe impl<T> Send for _gigundo_70_SyncCell<T> {}

unsafe fn __static_init__gigundo_70() -> _gigundo_70_SyncCell<[i16; 26]> {
    _gigundo_70_SyncCell(unsafe { 
    [
        (-(((2) * (128)) - (2)) as i16),
        (-(((2) * (128)) - (1)) as i16),
        (-((2) * (128)) as i16),
        (-(((2) * (128)) + (1)) as i16),
        (-(((2) * (128)) + (2)) as i16),
        (-(((1) * (128)) - (2)) as i16),
        (-(((1) * (128)) - (1)) as i16),
        (-((1) * (128)) as i16),
        (-(((1) * (128)) + (1)) as i16),
        (-(((1) * (128)) + (2)) as i16),
        (-(((0) * (128)) - (2)) as i16),
        (-(((0) * (128)) - (1)) as i16),
        (-((0) * (128)) as i16),
        (-(((0) * (128)) + (1)) as i16),
        (-(((0) * (128)) + (2)) as i16),
        ((((1) * (128)) - (2)) as i16),
        ((((1) * (128)) - (1)) as i16),
        (((1) * (128)) as i16),
        ((((1) * (128)) + (1)) as i16),
        ((((1) * (128)) + (2)) as i16),
        ((((2) * (128)) - (2)) as i16),
        ((((2) * (128)) - (1)) as i16),
        (((2) * (128)) as i16),
        ((((2) * (128)) + (1)) as i16),
        ((((2) * (128)) + (2)) as i16),
        32767_i16,
    ]

    })
}

/// The static, initialised exactly once.
pub static _gigundo_70: std::sync::OnceLock<_gigundo_70_SyncCell<[i16; 26]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _gigundo_70_get() -> &'static [i16; 26] {
    &_gigundo_70.get_or_init(|| unsafe { __static_init__gigundo_70() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _gigundo_70_get_mut() -> &'static mut [i16; 26] {
    let cell = _gigundo_70.get_or_init(|| unsafe { __static_init__gigundo_70() });
    &mut (*(cell as *const _gigundo_70_SyncCell<[i16; 26]> as *mut _gigundo_70_SyncCell<[i16; 26]>)).0
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RulesStub {
    pub HomingScatter: i32,
    pub BallisticScatter: i32,
    pub Gravity: i32,
    pub AtomDamage: i32,
    pub DropZoneRadius: i32,
}
impl Default for RulesStub {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RulesStub = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SessionStub {
    pub Type: GameEnum,
}
impl Default for SessionStub {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SessionStub = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub unsafe fn Distance_77(mut target1: i32, mut target2: i32) -> i32 {
    return (unsafe {
        let _coord1: u32 = (unsafe { As_Coord_78(target1) });
        let _coord2: u32 = (unsafe { As_Coord_78(target2) });
        Distance_50(_coord1, _coord2)
    });
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AbstractTypeClass {
    pub ID: i32,
    pub RTTI: RTTIType,
}
impl AbstractTypeClass {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).ID).write(0);
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_NONE);
    }
}
impl Default for AbstractTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AbstractTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct ObjectTypeClass {
    pub ID: i32,
    pub RTTI: RTTIType,
    pub GraphicName: [c_char; 16],
    pub IsFootprint: u32,
    pub IsSentient: u32,
    pub ImageData: *const c_void,
    pub FixupCoord: u32,
}
impl ObjectTypeClass {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        AbstractTypeClass::construct_1(this as *mut AbstractTypeClass, _a0);
        (&raw mut (*this).GraphicName).write([0; 16]);
        (&raw mut (*this).IsFootprint).write(0_u32);
        (&raw mut (*this).IsSentient).write(0_u32);
        (&raw mut (*this).ImageData).write(std::ptr::null());
        (&raw mut (*this).FixupCoord).write(0_u32);
        (*this).GraphicName[(0) as usize] = ('\0' as c_char);
    }
    pub unsafe fn Get_Image_Data(this: *const Self) -> *const c_void {
        return ((*this).ImageData);
    }
    pub unsafe fn Coord_Fixup(this: *const Self, mut coord: u32) -> u32 {
        return (if (((*this).FixupCoord) != (0_u32)) {
            (*this).FixupCoord
        } else {
            coord
        });
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TechnoTypeClass {
    pub ID: i32,
    pub RTTI: RTTIType,
    pub GraphicName: [c_char; 16],
    pub IsFootprint: u32,
    pub IsSentient: u32,
    pub ImageData: *const c_void,
    pub FixupCoord: u32,
}
impl TechnoTypeClass {
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        ObjectTypeClass::construct_1(this as *mut ObjectTypeClass, x);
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
#[derive(Copy, Clone)]
pub struct InfantryTypeClass {
    pub ID: i32,
    pub RTTI: RTTIType,
    pub GraphicName: [c_char; 16],
    pub IsFootprint: u32,
    pub IsSentient: u32,
    pub ImageData: *const c_void,
    pub FixupCoord: u32,
    pub IsDog: u32,
    pub Speed: SpeedType,
}
impl Default for InfantryTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BuildingTypeClass {
    pub ID: i32,
    pub RTTI: RTTIType,
    pub GraphicName: [c_char; 16],
    pub IsFootprint: u32,
    pub IsSentient: u32,
    pub ImageData: *const c_void,
    pub FixupCoord: u32,
    pub WidthVal: i32,
    pub HeightVal: i32,
}
impl BuildingTypeClass {
    pub unsafe fn Width(this: *const Self) -> i32 {
        return ((*this).WidthVal);
    }
    pub unsafe fn Height(this: *const Self) -> i32 {
        return ((*this).HeightVal);
    }
}
impl Default for BuildingTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BulletTypeClass {
    pub IsHigh: u32,
    pub IsShadow: u32,
    pub IsArcing: u32,
    pub IsDropping: u32,
    pub IsInvisible: u32,
    pub IsProximityArmed: u32,
    pub IsFlameEquipped: u32,
    pub IsFueled: u32,
    pub IsFaceless: u32,
    pub IsInaccurate: u32,
    pub IsTranslucent: u32,
    pub IsAntiAircraft: u32,
    pub IsAntiGround: u32,
    pub IsAntiSub: u32,
    pub IsDegenerate: u32,
    pub IsSubSurface: u32,
    pub IsParachuted: u32,
    pub IsGigundo: u32,
    pub Type: BulletType,
    pub ROT: u8,
    pub Arming: i32,
    pub Tumble: i32,
}
impl BulletTypeClass {
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        (&raw mut (*this).IsHigh).write(0_u32);
        (&raw mut (*this).IsShadow).write(0_u32);
        (&raw mut (*this).IsArcing).write(0_u32);
        (&raw mut (*this).IsDropping).write(0_u32);
        (&raw mut (*this).IsInvisible).write(0_u32);
        (&raw mut (*this).IsProximityArmed).write(0_u32);
        (&raw mut (*this).IsFlameEquipped).write(0_u32);
        (&raw mut (*this).IsFueled).write(0_u32);
        (&raw mut (*this).IsFaceless).write(0_u32);
        (&raw mut (*this).IsInaccurate).write(0_u32);
        (&raw mut (*this).IsTranslucent).write(0_u32);
        (&raw mut (*this).IsAntiAircraft).write(0_u32);
        (&raw mut (*this).IsAntiGround).write(0_u32);
        (&raw mut (*this).IsAntiSub).write(0_u32);
        (&raw mut (*this).IsDegenerate).write(0_u32);
        (&raw mut (*this).IsSubSurface).write(0_u32);
        (&raw mut (*this).IsParachuted).write(0_u32);
        (&raw mut (*this).IsGigundo).write(0_u32);
        (&raw mut (*this).Type).write(BulletType_BULLET_NONE);
        (&raw mut (*this).ROT).write(0_u8);
        (&raw mut (*this).Arming).write(0);
        (&raw mut (*this).Tumble).write(0);
    }
}
impl Default for BulletTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BulletTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AnimTypeClass {
    pub ID: i32,
    pub RTTI: RTTIType,
    pub GraphicName: [c_char; 16],
    pub IsFootprint: u32,
    pub IsSentient: u32,
    pub ImageData: *const c_void,
    pub FixupCoord: u32,
    pub IsNormalized: u32,
    pub IsGroundLayer: u32,
    pub IsTranslucent: u32,
    pub IsWhiteTrans: u32,
    pub IsFlameThrower: u32,
    pub IsScorcher: u32,
    pub IsCraterForming: u32,
    pub IsSticky: u32,
    pub IsTheater: u32,
    pub Type: AnimType,
    pub Size: i32,
    pub Biggest: i32,
    pub Damage: fixed,
    pub Delay: i32,
    pub Start: i32,
    pub LoopStart: i32,
    pub LoopEnd: i32,
    pub Stages: i32,
    pub Loops: i32,
    pub Sound: VocType,
    pub ChainTo: AnimType,
    pub VirtualStages: i32,
    pub VirtualScale: i32,
    pub VirtualName: *const c_char,
    pub VirtualAnim: AnimType,
    pub IniName: *const c_char,
}
impl AnimTypeClass {
pub unsafe fn Get_Image_Data(this: *const Self) -> *const c_void {
        return ((*this).ImageData);
    }
pub unsafe fn As_Reference(mut type_: AnimType) -> *mut AnimTypeClass {
        let mut idx: i32 = ((type_ as i32) + (1));
        if ((idx) < (0)) {
            idx = 0;
        }
        if ((idx) >= (130)) {
            idx = 129;
        }
        return &mut ((*AnimTypeSlots_145_get_mut())
            [(idx) as usize]);
    }
}
impl Default for AnimTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AnimTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct OverlayTypeClass {
    pub ID: i32,
    pub RTTI: RTTIType,
    pub GraphicName: [c_char; 16],
    pub IsFootprint: u32,
    pub IsSentient: u32,
    pub ImageData: *const c_void,
    pub FixupCoord: u32,
    pub IsHigh: u32,
    pub Type: OverlayType,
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
    pub IsHuman: u32,
    pub IsGPSActive: u32,
    pub IsVisionary: u32,
    pub RemapTableValue: *const c_void,
}
impl HouseClass {
pub unsafe fn Remap_Table(this: *const Self, mut forced: bool) -> *const c_void {
        return ((*this).RemapTableValue);
    }
pub unsafe fn As_Pointer(mut house: HousesType) -> *mut HouseClass {
        return (*HousePointerFixture_163_get_mut());
    }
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
pub struct FacingClass {
    CurrentFacing: u8,
    DesiredFacing: u8,
}
impl FacingClass {
    pub unsafe fn construct_1(this: *mut Self, mut dir: u8) {
        (&raw mut (*this).CurrentFacing).write(dir);
        (&raw mut (*this).DesiredFacing).write(dir);
    }
    pub unsafe fn construct_2(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).CurrentFacing).write((anon_16_DIR_N as u8));
        (&raw mut (*this).DesiredFacing).write((anon_16_DIR_N as u8));
    }
    pub unsafe fn to_u8(this: *const Self) -> u8 {
        return ((*this).CurrentFacing);
    }
    pub unsafe fn Current(this: *const Self) -> u8 {
        return ((*this).CurrentFacing);
    }
    pub unsafe fn Desired(this: *const Self) -> u8 {
        return ((*this).DesiredFacing);
    }
    pub unsafe fn Set_Desired(this: *mut Self, mut facing: u8) -> i32 {
        if (((*this).DesiredFacing as i32) != (facing as i32)) {
            (*this).DesiredFacing = facing;
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    pub unsafe fn Set_Current(this: *mut Self, mut facing: u8) -> i32 {
        if (((*this).CurrentFacing as i32) != (facing as i32)) {
            (*this).CurrentFacing = facing;
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    pub unsafe fn Set(this: *mut Self, mut facing: u8) {
        (unsafe { FacingClass::Set_Current(this, facing) });
        (unsafe { FacingClass::Set_Desired(this, facing) });
    }
    pub unsafe fn Get(this: *const Self) -> u8 {
        return (*this).CurrentFacing;
    }
    pub unsafe fn Is_Rotating(this: *const Self) -> i32 {
        return ((((*this).DesiredFacing as i32) != ((*this).CurrentFacing as i32)) as i32);
    }
    pub unsafe fn Difference_12(this: *const Self) -> i32 {
        return (((((*this).DesiredFacing as i32) - ((*this).CurrentFacing as i32)) as i8) as i32);
    }
    pub unsafe fn Difference_13(this: *const Self, mut facing: u8) -> i32 {
        return ((((facing as i32) - ((*this).CurrentFacing as i32)) as i8) as i32);
    }
    pub unsafe fn Rotation_Adjust(this: *mut Self, mut rate: i32) -> i32 {
        if ((unsafe { FacingClass::Is_Rotating((this).cast_const()) }) != 0) {
            rate = (unsafe { min_17(rate, 127) });
            let mut oldfacing: u8 = (*this).CurrentFacing;
            let mut diff: i32 = (unsafe { FacingClass::Difference_12((this).cast_const()) });
            if ((if ((diff) < (0)) { -(diff) } else { (diff) }) < (rate)) {
                (*this).CurrentFacing = (*this).DesiredFacing;
            } else {
                if ((diff) < (0)) {
                    (*this).CurrentFacing =
                        ((((*this).CurrentFacing as i32) - ((rate as u8) as i32)) as u8);
                } else {
                    (*this).CurrentFacing =
                        ((((*this).CurrentFacing as i32) + ((rate as u8) as i32)) as u8);
                }
            }
            return (((unsafe { Dir_To_32_39((*this).CurrentFacing) })
                != (unsafe { Dir_To_32_39(oldfacing) })) as i32);
        }
        return ((false) as i32);
    }
}
impl Default for FacingClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FacingClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CellClass {
    pub Overlay: OverlayType,
    pub OverlayData: u8,
    pub Land: LandType,
    pub OverrideLand: LandType,
    pub IsVisible: bool,
    pub BridgeHere: bool,
    pub BuildingHere: bool,
    pub TechnoFixture: *mut TechnoClass,
    pub ThreatAdjustCalls: i32,
    pub LastThreat: i32,
    pub LastThreatHouse: HousesType,
    pub TiberiumLevel: i32,
    pub ReduceTiberiumCalls: i32,
}
impl CellClass {
    pub unsafe fn Land_Type(this: *const Self) -> LandType {
        return (if (((*this).OverrideLand as i32) != (LandType_LAND_NONE as i32)) {
            (*this).OverrideLand
        } else {
            (*this).Land
        });
    }
    pub unsafe fn Cell_Techno(this: *const Self, mut x: i32, mut y: i32) -> *mut TechnoClass {
        return ((*this).TechnoFixture);
    }
    pub unsafe fn Is_Bridge_Here(this: *const Self) -> bool {
        return ((*this).BridgeHere);
    }
    pub unsafe fn Cell_Building(this: *const Self) -> bool {
        return ((*this).BuildingHere);
    }
    pub unsafe fn Adjust_Threat(this: *mut Self, mut house: HousesType, mut threat: i32) {
        (*this).ThreatAdjustCalls.postfix_inc();
        (*this).LastThreat = threat;
        (*this).LastThreatHouse = house;
    }
    pub unsafe fn Reduce_Tiberium(this: *mut Self, mut amount: i32) {
        (*this).ReduceTiberiumCalls.postfix_inc();
        (*this).TiberiumLevel -= amount;
        if (((*this).TiberiumLevel) < (0)) {
            (*this).TiberiumLevel = 0;
        }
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
pub struct RadarClass {
    pub RadarActive: bool,
    pub RadarActivateCalls: i32,
    pub FlagToRedrawCalls: i32,
    pub LastFlagComplete: bool,
}
impl RadarClass {
    pub unsafe fn Radar_Activate(this: *mut Self, mut control: i32) -> bool {
        (*this).RadarActivateCalls.postfix_inc();
        if (control != 0) {
            (*this).RadarActive = true;
        }
        return ((*this).RadarActive);
    }
    pub unsafe fn Is_Radar_Active(this: *mut Self) -> bool {
        return ((*this).RadarActive);
    }
    pub unsafe fn Flag_To_Redraw(this: *mut Self, mut complete: bool) {
        (*this).FlagToRedrawCalls.postfix_inc();
        (*this).LastFlagComplete = complete;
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
pub struct DisplayClass {
    pub RadarActive: bool,
    pub RadarActivateCalls: i32,
    pub FlagToRedrawCalls: i32,
    pub LastFlagComplete: bool,
    pub MapCellCalls: i32,
    pub LastMapCell: i16,
    pub RefreshCalls: i32,
    pub LastRefreshCell: i16,
    pub RemoveCalls: i32,
    pub LastRemoveObj: *const ObjectClass,
    pub LastRemoveLayer: LayerType,
    pub SubmitCalls: i32,
    pub LastSubmitObj: *const ObjectClass,
    pub LastSubmitLayer: LayerType,
    pub CoordToPixelResult: bool,
    pub PixelX: i32,
    pub PixelY: i32,
    pub CoordToPixelCalls: i32,
}
impl DisplayClass {
    pub unsafe fn Map_Cell(
        this: *mut Self,
        mut cell: i16,
        mut house: *mut HouseClass,
        mut check_radar_spied: bool,
        mut and_for_allies: bool,
    ) -> bool {
        (*this).MapCellCalls.postfix_inc();
        (*this).LastMapCell = cell;
        return (true);
    }
    pub unsafe fn Refresh_Cells(this: *mut Self, mut cell: i16, mut list: *const i16) {
        (*this).RefreshCalls.postfix_inc();
        (*this).LastRefreshCell = cell;
    }
    pub unsafe fn Remove(this: *mut Self, mut object: *const ObjectClass, mut layer: LayerType) {
        (*this).RemoveCalls.postfix_inc();
        (*this).LastRemoveObj = object;
        (*this).LastRemoveLayer = layer;
    }
    pub unsafe fn Submit(this: *mut Self, mut object: *const ObjectClass, mut layer: LayerType) {
        (*this).SubmitCalls.postfix_inc();
        (*this).LastSubmitObj = object;
        (*this).LastSubmitLayer = layer;
    }
    pub unsafe fn Coord_To_Pixel(
        this: *mut Self,
        mut coord: u32,
        mut x: *mut i32,
        mut y: *mut i32,
    ) -> bool {
        (*this).CoordToPixelCalls.postfix_inc();
        (*x) = (*this).PixelX;
        (*y) = (*this).PixelY;
        return ((*this).CoordToPixelResult);
    }
}
impl Default for DisplayClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DisplayClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MapClass {
    pub RadarActive: bool,
    pub RadarActivateCalls: i32,
    pub FlagToRedrawCalls: i32,
    pub LastFlagComplete: bool,
    pub MapCellCalls: i32,
    pub LastMapCell: i16,
    pub RefreshCalls: i32,
    pub LastRefreshCell: i16,
    pub RemoveCalls: i32,
    pub LastRemoveObj: *const ObjectClass,
    pub LastRemoveLayer: LayerType,
    pub SubmitCalls: i32,
    pub LastSubmitObj: *const ObjectClass,
    pub LastSubmitLayer: LayerType,
    pub CoordToPixelResult: bool,
    pub PixelX: i32,
    pub PixelY: i32,
    pub CoordToPixelCalls: i32,
    pub NearbyResult: i16,
    pub NearbyCalls: i32,
    pub LastNearbyCell: i16,
    pub SightCalls: i32,
    pub LastSightCell: i16,
    pub LastSightRange: i32,
    pub LastSightHouse: *mut HouseClass,
    pub LastSightIncremental: bool,
    pub ClosestResult: u32,
    pub ClosestCalls: i32,
    pub PlaceDownCalls: i32,
    pub PickUpCalls: i32,
    pub OverlapUpCalls: i32,
    pub OverlapDownCalls: i32,
}
impl MapClass {
    pub unsafe fn operator_index_2(this: *mut Self, mut coord: u32) -> *mut CellClass {
        return &mut ((*StubMapCells_79_get_mut())
            [((((unsafe { Coord_Cell_49(coord) }) as u16) as i32) & (16383)) as usize]);
    }
    pub unsafe fn operator_index_3(this: *const Self, mut coord: u32) -> *const CellClass {
        return &((*StubMapCells_79_get_mut())
            [((((unsafe { Coord_Cell_49(coord) }) as u16) as i32) & (16383)) as usize]);
    }
    pub unsafe fn operator_index_4(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return &mut ((*StubMapCells_79_get_mut())
            [(((cell as u16) as i32) & (16383)) as usize]);
    }
    pub unsafe fn operator_index_5(this: *const Self, mut cell: i16) -> *const CellClass {
        return &((*StubMapCells_79_get_mut())
            [(((cell as u16) as i32) & (16383)) as usize]);
    }
    pub unsafe fn Nearby_Location(
        this: *const Self,
        mut cell: i16,
        mut speed: SpeedType,
        mut zone: i32,
        mut check: i32,
        mut checkflagged: bool,
        mut locationmod: i32,
    ) -> i16 {
        (*(this as *mut MapClass)).NearbyCalls.postfix_inc();
        (*(this as *mut MapClass)).LastNearbyCell = cell;
        return ((*(this as *mut MapClass)).NearbyResult);
    }
    pub unsafe fn Sight_From(
        this: *mut Self,
        mut cell: i16,
        mut sightrange: i32,
        mut house: *mut HouseClass,
        mut incremental: bool,
    ) {
        (*this).SightCalls.postfix_inc();
        (*this).LastSightCell = cell;
        (*this).LastSightRange = sightrange;
        (*this).LastSightHouse = house;
        (*this).LastSightIncremental = incremental;
    }
    pub unsafe fn Closest_Free_Spot(this: *const Self, mut coord: u32, mut any: bool) -> u32 {
        (*(this as *mut MapClass)).ClosestCalls.postfix_inc();
        return ((*(this as *mut MapClass)).ClosestResult);
    }
    pub unsafe fn Place_Down(this: *mut Self, mut cell: i16, mut object: *mut ObjectClass) {
        (*this).PlaceDownCalls.postfix_inc();
    }
    pub unsafe fn Pick_Up(this: *mut Self, mut cell: i16, mut object: *mut ObjectClass) {
        (*this).PickUpCalls.postfix_inc();
    }
    pub unsafe fn Overlap_Down(this: *mut Self, mut cell: i16, mut object: *mut ObjectClass) {
        (*this).OverlapDownCalls.postfix_inc();
    }
    pub unsafe fn Overlap_Up(this: *mut Self, mut cell: i16, mut object: *mut ObjectClass) {
        (*this).OverlapUpCalls.postfix_inc();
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
pub struct LogicStub {
    pub Items: [*mut ObjectClass; 64],
    pub CountVal: i32,
    pub SubmitCalls: i32,
    pub DeleteCalls: i32,
}
impl LogicStub {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).CountVal);
    }
    pub unsafe fn operator_index(this: *const Self, mut index: i32) -> *mut ObjectClass {
        return ((*this).Items[(index) as usize]);
    }
    pub unsafe fn Submit(this: *mut Self, mut obj: *mut ObjectClass) {
        (*this).SubmitCalls.postfix_inc();
        if (((*this).CountVal) < (64)) {
            (*this).Items[((*this).CountVal.postfix_inc()) as usize] = obj;
        }
    }
    pub unsafe fn Delete(this: *mut Self, mut obj: *mut ObjectClass) {
        (*this).DeleteCalls.postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).CountVal)) {
                'for_body: {
                    if (((*this).Items[(i) as usize]) == (obj)) {
                        {
                            let mut j: i32 = ((i) + (1));
                            'loop__2: while ((j) < ((*this).CountVal)) {
                                'for_body_2: {
                                    (*this).Items[((j) - (1)) as usize] =
                                        (*this).Items[(j) as usize];
                                }
                                j.postfix_inc();
                            }
                        }
                        (*this).CountVal.postfix_dec();
                        break 'loop_;
                    }
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for LogicStub {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: LogicStub = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct AbstractClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub Coord: u32,
    pub Height: i32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
}
impl AbstractClass {
pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        (&raw mut (*this).RTTI).write(rtti);
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).Coord).write(4294967295_u32);
        (&raw mut (*this).Height).write(0);
    }
pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).ID).write(0);
        (&raw mut (*this).Coord).write(0_u32);
        (&raw mut (*this).Height).write(0);
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).IsRecentlyCreated).write(0_u32);
    }
pub unsafe fn Name(this: *const Self) -> *const c_char {
        return (c"").as_ptr();
    }
pub unsafe fn Owner(this: *const Self) -> HousesType {
        return HousesType_HOUSE_NONE;
    }
pub unsafe fn As_Target(this: *const Self) -> i32 {
        return (unsafe {
            let _kind: RTTIType = (*this).RTTI;
            let _value: i32 = (*this).ID;
            Build_Target_6(_kind, _value)
        });
    }
pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return ((*this).RTTI);
    }
pub unsafe fn Center_Coord(this: *const Self) -> u32 {
        return (*this).Coord;
    }
pub unsafe fn Target_Coord(this: *const Self) -> u32 {
        return (*this).Coord;
    }
pub unsafe fn Direction_10(this: *const Self, mut object: *const AbstractClass) -> u8 {
        return (unsafe {
            Direction_44(
                (unsafe { AbstractClass::Center_Coord(this as *mut AbstractClass) }),
                (unsafe { AbstractClass::Target_Coord(&raw const (*object)) }),
            )
        });
    }
pub unsafe fn Direction_11(this: *const Self, mut coord: u32) -> u8 {
        return (unsafe { Direction_44((unsafe { AbstractClass::Center_Coord(this as *mut AbstractClass) }), coord) });
    }
pub unsafe fn Direction_12(this: *const Self, mut target: i32) -> u8 {
        return (unsafe {
            Direction_44(
                (unsafe { AbstractClass::Center_Coord(this as *mut AbstractClass) }),
                (unsafe { As_Coord_78(target) }),
            )
        });
    }
pub unsafe fn Direction_13(this: *const Self, mut cell: i16) -> u8 {
        return (unsafe {
            Direction_45(
                (unsafe { Coord_Cell_49((unsafe { AbstractClass::Center_Coord(this as *mut AbstractClass) })) }),
                cell,
            )
        });
    }
pub unsafe fn Distance_15(this: *const Self, mut coord: u32) -> i32 {
        return (unsafe { Distance_50((unsafe { AbstractClass::Center_Coord(this as *mut AbstractClass) }), coord) });
    }
pub unsafe fn Distance_16(this: *const Self, mut object: *const AbstractClass) -> i32 {
        return (unsafe {
            Distance_50(
                (unsafe { AbstractClass::Center_Coord(this as *mut AbstractClass) }),
                (unsafe { AbstractClass::Target_Coord(&raw const (*object)) }),
            )
        });
    }
pub unsafe fn Can_Enter_Cell(this: *const Self, mut _a0: i16, mut _a1: FacingType) -> MoveType {
        return MoveType_MOVE_OK;
    }
pub unsafe fn AI(this: *mut Self) {}
pub unsafe fn Set_Active(this: *mut Self) {
        (*this).IsActive = (true as u32);
        (*this).IsRecentlyCreated = (true as u32);
    }
pub unsafe fn Distance_14(this: *const Self, mut target: i32) -> i32 {
        let mut obj: *mut BuildingClass = (unsafe { As_Building_89(target, true) });
        let mut dist: i32 =
            (unsafe { AbstractClass::Distance_15(this as *mut AbstractClass, (unsafe { As_Coord_78(target) })) });
        if (!(obj).is_null()) && ((*obj).IsActive != 0) {
            dist -= (((unsafe {
                BuildingTypeClass::Width(&raw const (*((*obj).Class).cast_const()))
            }) + (unsafe {
                BuildingTypeClass::Height(&raw const (*((*obj).Class).cast_const()))
            })) * ((256) / (4)));
            if ((dist) < (0)) {
                dist = 0;
            }
        }
        return (dist);
    }
}
pub type anon_86 = u32;
pub const anon_86_FLIGHT_LEVEL: anon_86 = 256;
#[repr(C)]
#[derive(Clone)]
pub struct ObjectClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub Coord: u32,
    pub Height: i32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask: u32,
    pub IsAnimAttached: u32,
    pub IsFalling: u32,
    pub Riser: i32,
    pub Strength: i16,
    pub StubTypeObj: ObjectTypeClass,
    pub EnterCellResult: MoveType,
    pub DamageResult: ResultType,
    pub MarkCalls: i32,
    pub MarkForRedrawCalls: i32,
    pub LimboCalls: i32,
    pub UnlimboCalls: i32,
    pub DetachAllCalls: i32,
    pub UnselectAllCalls: i32,
    pub HiddenCalls: i32,
    pub PerCellCalls: i32,
    pub LastPerCell: PCPType,
    pub FireOutCalls: i32,
    pub SelectCalls: i32,
    pub TakeDamageCalls: i32,
    pub LastDamage: i32,
    pub LastDamageWarhead: WarheadType,
    pub LastDamageSource: *mut TechnoClass,
}
impl ObjectClass {
pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        AbstractClass::construct_2(this as *mut AbstractClass, rtti, id);
        ObjectTypeClass::construct_1(&raw mut (*this).StubTypeObj, std::ptr::null());
        (&raw mut (*this).IsDown).write(0_u32);
        (&raw mut (*this).IsToDamage).write(0_u32);
        (&raw mut (*this).IsToDisplay).write(0_u32);
        (&raw mut (*this).IsInLimbo).write(0_u32);
        (&raw mut (*this).IsSelected).write(0_u32);
        (&raw mut (*this).IsSelectedMask).write(0_u32);
        (&raw mut (*this).IsAnimAttached).write(0_u32);
        (&raw mut (*this).IsFalling).write(0_u32);
        (&raw mut (*this).Riser).write(0);
        (&raw mut (*this).Strength).write(0_i16);
        
        (&raw mut (*this).EnterCellResult).write(MoveType_MOVE_OK);
        (&raw mut (*this).DamageResult).write(ResultType_RESULT_NONE);
        (&raw mut (*this).MarkCalls).write(0);
        (&raw mut (*this).MarkForRedrawCalls).write(0);
        (&raw mut (*this).LimboCalls).write(0);
        (&raw mut (*this).UnlimboCalls).write(0);
        (&raw mut (*this).DetachAllCalls).write(0);
        (&raw mut (*this).UnselectAllCalls).write(0);
        (&raw mut (*this).HiddenCalls).write(0);
        (&raw mut (*this).PerCellCalls).write(0);
        (&raw mut (*this).LastPerCell).write(PCPType_PCP_START);
        (&raw mut (*this).FireOutCalls).write(0);
        (&raw mut (*this).SelectCalls).write(0);
        (&raw mut (*this).TakeDamageCalls).write(0);
        (&raw mut (*this).LastDamage).write(0);
        (&raw mut (*this).LastDamageWarhead).write(WarheadType_WARHEAD_NONE);
        (&raw mut (*this).LastDamageSource).write(std::ptr::null_mut());
    }
pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        AbstractClass::construct_1(this as *mut AbstractClass, x);
        (&raw mut (*this).IsDown).write(0_u32);
        (&raw mut (*this).IsToDamage).write(0_u32);
        (&raw mut (*this).IsToDisplay).write(0_u32);
        (&raw mut (*this).IsInLimbo).write(0_u32);
        (&raw mut (*this).IsSelected).write(0_u32);
        (&raw mut (*this).IsSelectedMask).write(0_u32);
        (&raw mut (*this).IsAnimAttached).write(0_u32);
        (&raw mut (*this).IsFalling).write(0_u32);
        (&raw mut (*this).Riser).write(0);
        (&raw mut (*this).Strength).write(0_i16);
        ObjectTypeClass::construct_1(&raw mut (*this).StubTypeObj, x);
        (&raw mut (*this).EnterCellResult).write(MoveType_MOVE_OK);
        (&raw mut (*this).DamageResult).write(ResultType_RESULT_NONE);
        (&raw mut (*this).MarkCalls).write(0);
        (&raw mut (*this).MarkForRedrawCalls).write(0);
        (&raw mut (*this).LimboCalls).write(0);
        (&raw mut (*this).UnlimboCalls).write(0);
        (&raw mut (*this).DetachAllCalls).write(0);
        (&raw mut (*this).UnselectAllCalls).write(0);
        (&raw mut (*this).HiddenCalls).write(0);
        (&raw mut (*this).PerCellCalls).write(0);
        (&raw mut (*this).LastPerCell).write(PCPType_PCP_START);
        (&raw mut (*this).FireOutCalls).write(0);
        (&raw mut (*this).SelectCalls).write(0);
        (&raw mut (*this).TakeDamageCalls).write(0);
        (&raw mut (*this).LastDamage).write(0);
        (&raw mut (*this).LastDamageWarhead).write(WarheadType_WARHEAD_NONE);
        (&raw mut (*this).LastDamageSource).write(std::ptr::null_mut());
    }
pub unsafe fn Is_Infantry(this: *const Self) -> bool {
        return (((*this).RTTI as i32) == (RTTIType_RTTI_INFANTRY as i32));
    }
pub unsafe fn Is_Foot(this: *const Self) -> bool {
        return ((((((*this).RTTI as i32) == (RTTIType_RTTI_INFANTRY as i32))
            || (((*this).RTTI as i32) == (RTTIType_RTTI_UNIT as i32)))
            || (((*this).RTTI as i32) == (RTTIType_RTTI_VESSEL as i32)))
            || (((*this).RTTI as i32) == (RTTIType_RTTI_AIRCRAFT as i32)));
    }
pub unsafe fn Is_Techno(this: *const Self) -> bool {
        return (((((((*this).RTTI as i32) == (RTTIType_RTTI_BUILDING as i32))
            || (((*this).RTTI as i32) == (RTTIType_RTTI_UNIT as i32)))
            || (((*this).RTTI as i32) == (RTTIType_RTTI_INFANTRY as i32)))
            || (((*this).RTTI as i32) == (RTTIType_RTTI_VESSEL as i32)))
            || (((*this).RTTI as i32) == (RTTIType_RTTI_AIRCRAFT as i32)));
    }
pub unsafe fn Get_Image_Data(this: *const Self) -> *const c_void {
        return (unsafe {
            ObjectTypeClass::Get_Image_Data(&raw const (*(unsafe { ObjectClass::Class_Of(this as *mut ObjectClass) })))
        });
    }
pub unsafe fn Class_Of(this: *const Self) -> *const ObjectTypeClass {
        return &((*this).StubTypeObj);
    }
pub unsafe fn In_Which_Layer(this: *const Self) -> LayerType {
        if (((*this).Height)
            < ((anon_86_FLIGHT_LEVEL as i32) - ((anon_86_FLIGHT_LEVEL as i32) / (3))))
        {
            return (LayerType_LAYER_GROUND);
        }
        return (LayerType_LAYER_TOP);
    }
pub unsafe fn Target_Coord(this: *const Self) -> u32 {
        return (unsafe {
            let _coord1: u32 = (unsafe { XY_Coord_26(0_u16, ((-(*this).Height as i16) as u16)) });
            let _coord2: u32 = (unsafe { ObjectClass::Center_Coord(this as *mut ObjectClass) });
            Coord_Add_34(_coord1, _coord2)
        });
    }
pub unsafe fn Center_Coord(this: *const Self) -> u32 {
        return ((*this).Coord);
    }
pub unsafe fn Render_Coord(this: *const Self) -> u32 {
        return (unsafe { ObjectClass::Center_Coord(this as *mut ObjectClass) });
    }
pub unsafe fn Sort_Y(this: *const Self) -> u32 {
        return ((*this).Coord);
    }
pub unsafe fn Can_Enter_Cell(this: *const Self, mut _a0: i16, mut _a1: FacingType) -> MoveType {
        return ((*this).EnterCellResult);
    }
pub unsafe fn Mark_For_Redraw(this: *mut Self) {
        (*this).MarkForRedrawCalls.postfix_inc();
        (*this).IsToDisplay = (true as u32);
    }
pub unsafe fn Unselect_All_Players(this: *mut Self) {
        (*this).UnselectAllCalls.postfix_inc();
        (*this).IsSelected = (false as u32);
        (*this).IsSelectedMask = 0_u32;
    }
pub unsafe fn Detach_All(this: *mut Self, mut all: bool) {
        (*this).DetachAllCalls.postfix_inc();
    }
pub unsafe fn Hidden(this: *mut Self) {
        (*this).HiddenCalls.postfix_inc();
    }
pub unsafe fn Per_Cell_Process(this: *mut Self, mut pcp: PCPType) {
        (*this).PerCellCalls.postfix_inc();
        (*this).LastPerCell = pcp;
    }
pub unsafe fn Fire_Out(this: *mut Self) {
        (*this).FireOutCalls.postfix_inc();
    }
pub unsafe fn Select(this: *mut Self, mut allow_mixed: bool) -> bool {
        (*this).SelectCalls.postfix_inc();
        return (true);
    }
pub unsafe fn Take_Damage(
        this: *mut Self,
        damage: *mut i32,
        mut distance: i32,
        mut warhead: WarheadType,
        mut source: *mut TechnoClass,
        mut forced: bool,
    ) -> ResultType {
        (*this).TakeDamageCalls.postfix_inc();
        (*this).LastDamage = (*damage);
        (*this).LastDamageWarhead = warhead;
        (*this).LastDamageSource = source;
        (*this).Strength = ((((*this).Strength as i32) - (*damage)) as i16);
        return ((*this).DamageResult);
    }
pub unsafe fn Limbo(this: *mut Self) -> bool {
        (*this).LimboCalls.postfix_inc();
        if (*GameActive_72_get_mut())
            && (!((*this).IsInLimbo != 0))
        {
            (unsafe { ObjectClass::Unselect_All_Players(this as *mut ObjectClass) });
            (unsafe { ObjectClass::Detach_All(this as *mut ObjectClass, true) });
            (unsafe { ObjectClass::Mark(this as *mut ObjectClass, MarkType_MARK_UP) });
            (unsafe {
                let _object: *const ObjectClass = (this).cast_const();
                let _layer: LayerType =
                    (unsafe { ObjectClass::In_Which_Layer((this).cast_const()) });
                DisplayClass::Remove(&raw mut (*(Map_84_get_mut() as *mut MapClass as *mut DisplayClass)),
                    _object,
                    _layer,
                )
            });
            if ((*(unsafe { ObjectClass::Class_Of((this).cast_const()) })).IsSentient != 0) {
                (unsafe {
                    LogicStub::Delete(
                        &raw mut (*Logic_85_get_mut()),
                        this,
                    )
                });
            }
            (unsafe { ObjectClass::Hidden(this as *mut ObjectClass) });
            (*this).IsInLimbo = (true as u32);
            (*this).IsToDisplay = (false as u32);
            return (true);
        }
        return (false);
    }
pub unsafe fn Unlimbo(this: *mut Self, mut coord: u32, mut facing: u8) -> bool {
        (*this).UnlimboCalls.postfix_inc();
        if ((*GameActive_72_get_mut())
            && ((*this).IsInLimbo != 0))
            && (!((*this).IsDown != 0))
        {
            if ((*ScenarioInit_73_get_mut()) != 0)
                || (((unsafe {
                    ObjectClass::Can_Enter_Cell(
                        (this).cast_const(),
                        (unsafe { Coord_Cell_49(coord) }),
                        FacingType_FACING_NONE,
                    )
                }) as i32)
                    == (MoveType_MOVE_OK as i32))
            {
                (*this).IsInLimbo = (false as u32);
                (*this).IsToDisplay = (false as u32);
                (*this).Coord = (unsafe {
                    ObjectTypeClass::Coord_Fixup(
                        &raw const (*(unsafe { ObjectClass::Class_Of((this).cast_const()) })),
                        coord,
                    )
                });
                if (unsafe { ObjectClass::Mark(this as *mut ObjectClass, MarkType_MARK_DOWN) }) {
                    if ((*this).IsActive != 0) {
                        if (((unsafe { ObjectClass::In_Which_Layer((this).cast_const()) }) as i32)
                            != (LayerType_LAYER_NONE as i32))
                        {
                            (unsafe {
                                let _object: *const ObjectClass = (this).cast_const();
                                let _layer: LayerType =
                                    (unsafe { ObjectClass::In_Which_Layer((this).cast_const()) });
                                DisplayClass::Submit(&raw mut (*(Map_84_get_mut() as *mut MapClass as *mut DisplayClass)),
                                    _object,
                                    _layer,
                                )
                            });
                        }
                        if ((*(unsafe { ObjectClass::Class_Of((this).cast_const()) })).IsSentient
                            != 0)
                        {
                            (unsafe {
                                LogicStub::Submit(
                                    &raw mut (*Logic_85_get_mut()),
                                    this,
                                )
                            });
                        }
                    }
                    return (true);
                }
            }
        }
        return (false);
    }
pub unsafe fn Detach(this: *mut Self, mut target: i32, mut all: bool) {}
pub unsafe fn Draw_It(this: *const Self, mut x: i32, mut y: i32, mut window: WindowNumberType) {
    }
pub unsafe fn Render(this: *const Self, mut forced: bool) -> bool {
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        let mut coord: u32 = (unsafe { ObjectClass::Render_Coord(this as *mut ObjectClass) });
        if (((forced) || ((*this).IsToDisplay != 0)) && ((*this).IsDown != 0))
            && (!((*this).IsInLimbo != 0))
        {
            (*(this as *mut ObjectClass)).IsToDisplay = (false as u32);
            if (unsafe { DisplayClass::Coord_To_Pixel(&raw mut (*(Map_84_get_mut() as *mut MapClass as *mut DisplayClass)),
                    coord,
                    &mut x,
                    &mut y,
                )
            }) {
                if (((*this).RTTI as i32) == (RTTIType_RTTI_ANIM as i32)) {
                    (unsafe { (*(this as *const AnimClass)).Draw_It(x, y, WindowNumberType_WINDOW_TACTICAL) });
                } else {
                    (unsafe { ObjectClass::Draw_It(this as *mut ObjectClass, x, y, WindowNumberType_WINDOW_TACTICAL) });
                }
                return (true);
            }
        }
        return (false);
    }
pub unsafe fn AI(this: *mut Self) {
        if ((*this).IsFalling != 0) {
            let mut layer: LayerType =
                (unsafe { ObjectClass::In_Which_Layer((this).cast_const()) });
            (*this).Height += (*this).Riser;
            if (((*this).Height) <= (0)) {
                (*this).Height = 0;
                (*this).IsFalling = (false as u32);
                (unsafe { ObjectClass::Per_Cell_Process(this as *mut ObjectClass, PCPType_PCP_END) });
                (unsafe { Shorten_Attached_Anims_87(this) });
            }
            if ((*this).IsAnimAttached != 0) {
                (*this).Riser -= 1;
                (*this).Riser = (unsafe { max_18((*this).Riser, -3_i32) });
            } else {
                (*this).Riser -= (*Rule_74_get_mut()).Gravity;
                (*this).Riser = (unsafe { max_18((*this).Riser, -100_i32) });
            }
            if ((layer as i32)
                != ((unsafe { ObjectClass::In_Which_Layer((this).cast_const()) }) as i32))
            {
                (unsafe {
                    DisplayClass::Remove(&raw mut (*(Map_84_get_mut() as *mut MapClass as *mut DisplayClass)),
                        (this).cast_const(),
                        layer,
                    )
                });
                (unsafe {
                    let _object: *const ObjectClass = (this).cast_const();
                    let _layer: LayerType =
                        (unsafe { ObjectClass::In_Which_Layer((this).cast_const()) });
                    DisplayClass::Submit(&raw mut (*(Map_84_get_mut() as *mut MapClass as *mut DisplayClass)),
                        _object,
                        _layer,
                    )
                });
                if ((*(unsafe { ObjectClass::Class_Of((this).cast_const()) })).IsFootprint != 0) {
                    if (((unsafe { ObjectClass::In_Which_Layer((this).cast_const()) }) as i32)
                        == (LayerType_LAYER_GROUND as i32))
                    {
                        (unsafe {
                            let _cell: i16 = (unsafe {
                                Coord_Cell_49(
                                    (unsafe { ObjectClass::Center_Coord((this).cast_const()) }),
                                )
                            });
                            let _object: *mut ObjectClass = this;
                            MapClass::Place_Down(
                                &raw mut (*Map_84_get_mut()),
                                _cell,
                                _object,
                            )
                        });
                    } else {
                        (unsafe {
                            let _cell: i16 = (unsafe {
                                Coord_Cell_49(
                                    (unsafe { ObjectClass::Center_Coord((this).cast_const()) }),
                                )
                            });
                            let _object: *mut ObjectClass = this;
                            MapClass::Pick_Up(
                                &raw mut (*Map_84_get_mut()),
                                _cell,
                                _object,
                            )
                        });
                    }
                }
            }
        }
    }
pub unsafe fn Mark(this: *mut Self, mut mark: MarkType) -> bool {
        (*this).MarkCalls.postfix_inc();
        if (!((*this).IsInLimbo != 0)) && ((*this).IsActive != 0) {
            if ((mark as i32) == (MarkType_MARK_CHANGE as i32))
                || ((mark as i32) == (MarkType_MARK_CHANGE_REDRAW as i32))
            {
                if ((*this).IsToDisplay != 0)
                    && ((mark as i32) != (MarkType_MARK_CHANGE_REDRAW as i32))
                {
                    return (false);
                }
                if ((*this).IsDown != 0) {
                    (unsafe { ObjectClass::Mark_For_Redraw(this as *mut ObjectClass) });
                    return (true);
                }
                return (false);
            }
            if ((mark as i32) == (MarkType_MARK_OVERLAP_UP as i32)) {
                if (((*this).IsDown as i32) == (true as i32)) {
                    if ((*(unsafe { ObjectClass::Class_Of((this).cast_const()) })).IsFootprint != 0)
                    {
                        (unsafe {
                            let _cell: i16 = (unsafe { Coord_Cell_49((*this).Coord) });
                            let _object: *mut ObjectClass = this;
                            MapClass::Overlap_Up(
                                &raw mut (*Map_84_get_mut()),
                                _cell,
                                _object,
                            )
                        });
                    }
                    (unsafe { ObjectClass::Mark_For_Redraw(this as *mut ObjectClass) });
                    return (true);
                }
                return (false);
            }
            if ((mark as i32) == (MarkType_MARK_OVERLAP_DOWN as i32)) {
                if (((*this).IsDown as i32) == (true as i32)) {
                    if ((*(unsafe { ObjectClass::Class_Of((this).cast_const()) })).IsFootprint != 0)
                    {
                        (unsafe {
                            let _cell: i16 = (unsafe { Coord_Cell_49((*this).Coord) });
                            let _object: *mut ObjectClass = this;
                            MapClass::Overlap_Down(
                                &raw mut (*Map_84_get_mut()),
                                _cell,
                                _object,
                            )
                        });
                    }
                    (unsafe { ObjectClass::Mark_For_Redraw(this as *mut ObjectClass) });
                    return (true);
                }
                return (false);
            }
            let mut threat: i32 = 0;
            let mut house: HousesType = HousesType_HOUSE_NONE;
            let mut cell: i16 = 0_i16;
            let mut tech: *mut TechnoClass = std::ptr::null_mut();
            if (unsafe { ObjectClass::Is_Techno((this).cast_const()) }) {
                tech = (this as *mut TechnoClass);
                threat = (unsafe { TechnoClass::Risk(&raw const (*(tech).cast_const())) });
                house = (unsafe { TechnoClass::Owner(&raw const (*(tech).cast_const())) });
                cell = (unsafe { Coord_Cell_49((*this).Coord) });
            } else {
                tech = std::ptr::null_mut();
            }
            if ((mark as i32) == (MarkType_MARK_DOWN as i32)) && (!((*this).IsDown != 0)) {
                if ((!(tech).is_null())
                    && (((*Session_75_get_mut()).Type as i32)
                        == (GameEnum_GAME_NORMAL as i32)))
                    && (((unsafe { ObjectClass::In_Which_Layer((this).cast_const()) }) as i32)
                        == (LayerType_LAYER_GROUND as i32))
                {
                    (unsafe {
                        CellClass::Adjust_Threat(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_4(
                                    &raw mut (*Map_84_get_mut()),
                                    cell,
                                )
                            })),
                            house,
                            threat,
                        )
                    });
                }
                (*this).IsDown = (true as u32);
                (unsafe { ObjectClass::Mark_For_Redraw(this as *mut ObjectClass) });
                return (true);
            }
            if ((mark as i32) == (MarkType_MARK_UP as i32)) && ((*this).IsDown != 0) {
                if ((!(tech).is_null())
                    && (((*Session_75_get_mut()).Type as i32)
                        == (GameEnum_GAME_NORMAL as i32)))
                    && (((unsafe { ObjectClass::In_Which_Layer((this).cast_const()) }) as i32)
                        == (LayerType_LAYER_GROUND as i32))
                {
                    (unsafe {
                        CellClass::Adjust_Threat(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_4(
                                    &raw mut (*Map_84_get_mut()),
                                    cell,
                                )
                            })),
                            house,
                            -threat,
                        )
                    });
                }
                if ((*(unsafe { ObjectClass::Class_Of((this).cast_const()) })).IsFootprint != 0) {
                    (unsafe {
                        let _cell: i16 = (unsafe { Coord_Cell_49((*this).Coord) });
                        let _object: *mut ObjectClass = this;
                        MapClass::Overlap_Up(
                            &raw mut (*Map_84_get_mut()),
                            _cell,
                            _object,
                        )
                    });
                }
                (*this).IsDown = (false as u32);
                return (true);
            }
        }
        return (false);
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct TechnoClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub Coord: u32,
    pub Height: i32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask: u32,
    pub IsAnimAttached: u32,
    pub IsFalling: u32,
    pub Riser: i32,
    pub Strength: i16,
    pub StubTypeObj: ObjectTypeClass,
    pub EnterCellResult: MoveType,
    pub DamageResult: ResultType,
    pub MarkCalls: i32,
    pub MarkForRedrawCalls: i32,
    pub LimboCalls: i32,
    pub UnlimboCalls: i32,
    pub DetachAllCalls: i32,
    pub UnselectAllCalls: i32,
    pub HiddenCalls: i32,
    pub PerCellCalls: i32,
    pub LastPerCell: PCPType,
    pub FireOutCalls: i32,
    pub SelectCalls: i32,
    pub TakeDamageCalls: i32,
    pub LastDamage: i32,
    pub LastDamageWarhead: WarheadType,
    pub LastDamageSource: *mut TechnoClass,
    pub House: *mut HouseClass,
    pub Type: *mut TechnoTypeClass,
    pub RiskValue: i32,
}
impl TechnoClass {
    pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        ObjectClass::construct_2(this as *mut ObjectClass, rtti, id);
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).Type).write(std::ptr::null_mut());
        (&raw mut (*this).RiskValue).write(0);
    }
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        ObjectClass::construct_1(this as *mut ObjectClass, x);
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).Type).write(std::ptr::null_mut());
        (&raw mut (*this).RiskValue).write(0);
    }
    pub unsafe fn Class_Of(this: *const Self) -> *const TechnoTypeClass {
        return &(*(*this).Type);
    }
    pub unsafe fn Owner(this: *const Self) -> HousesType {
        return if ((!((*this).House).is_null()) && (!((*(*this).House).Class).is_null())) {
            (*(*(*this).House).Class).House
        } else {
            HousesType_HOUSE_NONE
        };
    }
    pub unsafe fn Risk(this: *const Self) -> i32 {
        return ((*this).RiskValue);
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
#[derive(Clone)]
pub struct InfantryClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub Coord: u32,
    pub Height: i32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask: u32,
    pub IsAnimAttached: u32,
    pub IsFalling: u32,
    pub Riser: i32,
    pub Strength: i16,
    pub StubTypeObj: ObjectTypeClass,
    pub EnterCellResult: MoveType,
    pub DamageResult: ResultType,
    pub MarkCalls: i32,
    pub MarkForRedrawCalls: i32,
    pub LimboCalls: i32,
    pub UnlimboCalls: i32,
    pub DetachAllCalls: i32,
    pub UnselectAllCalls: i32,
    pub HiddenCalls: i32,
    pub PerCellCalls: i32,
    pub LastPerCell: PCPType,
    pub FireOutCalls: i32,
    pub SelectCalls: i32,
    pub TakeDamageCalls: i32,
    pub LastDamage: i32,
    pub LastDamageWarhead: WarheadType,
    pub LastDamageSource: *mut TechnoClass,
    pub House: *mut HouseClass,
    pub Type: *mut TechnoTypeClass,
    pub RiskValue: i32,
    pub Class: *mut InfantryTypeClass,
    pub PrimaryFacing: FacingClass,
    pub WasSelected: u32,
    pub StubUnlimboResult: bool,
    pub MarkResult: bool,
    pub DogUnlimboCalls: i32,
    pub LastUnlimboCoord: u32,
    pub LastUnlimboDir: u8,
    pub DogDoActionCalls: i32,
    pub LastDoAction: DoType,
    pub DogSelectCalls: i32,
    pub DogMarkCalls: i32,
    pub DeletedCount: i32,
}
impl InfantryClass {
    pub unsafe fn operator_delete(mut ptr: *mut c_void) {
        if !(ptr).is_null() {
            (*(ptr as *mut InfantryClass)).DeletedCount.postfix_inc();
        }
    }
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        TechnoClass::construct_1(this as *mut TechnoClass, x);
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        FacingClass::construct_2(&raw mut (*this).PrimaryFacing, x);
        (&raw mut (*this).WasSelected).write(0_u32);
        (&raw mut (*this).StubUnlimboResult).write(true);
        (&raw mut (*this).MarkResult).write(true);
        (&raw mut (*this).DogUnlimboCalls).write(0);
        (&raw mut (*this).LastUnlimboCoord).write(0_u32);
        (&raw mut (*this).LastUnlimboDir).write((anon_16_DIR_N as u8));
        (&raw mut (*this).DogDoActionCalls).write(0);
        (&raw mut (*this).LastDoAction).write(DoType_DO_NONE);
        (&raw mut (*this).DogSelectCalls).write(0);
        (&raw mut (*this).DogMarkCalls).write(0);
        (&raw mut (*this).DeletedCount).write(0);
    }
    pub unsafe fn Unlimbo(this: *mut Self, mut coord: u32, mut dir: u8) -> bool {
        (*this).DogUnlimboCalls.postfix_inc();
        (*this).LastUnlimboCoord = coord;
        (*this).LastUnlimboDir = dir;
        return ((*this).StubUnlimboResult);
    }
    pub unsafe fn Do_Action(this: *mut Self, mut todo: DoType, mut force: bool) -> bool {
        (*this).DogDoActionCalls.postfix_inc();
        (*this).LastDoAction = todo;
        return (true);
    }
    pub unsafe fn Select(this: *mut Self, mut allow_mixed: bool) -> bool {
        (*this).DogSelectCalls.postfix_inc();
        return (true);
    }
    pub unsafe fn Mark(this: *mut Self, mut mark: MarkType) -> bool {
        (*this).DogMarkCalls.postfix_inc();
        return ((*this).MarkResult);
    }
}
impl Default for InfantryClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct AircraftClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub Coord: u32,
    pub Height: i32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask: u32,
    pub IsAnimAttached: u32,
    pub IsFalling: u32,
    pub Riser: i32,
    pub Strength: i16,
    pub StubTypeObj: ObjectTypeClass,
    pub EnterCellResult: MoveType,
    pub DamageResult: ResultType,
    pub MarkCalls: i32,
    pub MarkForRedrawCalls: i32,
    pub LimboCalls: i32,
    pub UnlimboCalls: i32,
    pub DetachAllCalls: i32,
    pub UnselectAllCalls: i32,
    pub HiddenCalls: i32,
    pub PerCellCalls: i32,
    pub LastPerCell: PCPType,
    pub FireOutCalls: i32,
    pub SelectCalls: i32,
    pub TakeDamageCalls: i32,
    pub LastDamage: i32,
    pub LastDamageWarhead: WarheadType,
    pub LastDamageSource: *mut TechnoClass,
    pub House: *mut HouseClass,
    pub Type: *mut TechnoTypeClass,
    pub RiskValue: i32,
    pub LayerResult: LayerType,
}
impl AircraftClass {
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        TechnoClass::construct_1(this as *mut TechnoClass, x);
        (&raw mut (*this).LayerResult).write(LayerType_LAYER_TOP);
    }
    pub unsafe fn In_Which_Layer(this: *const Self) -> LayerType {
        return ((*this).LayerResult);
    }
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
#[derive(Clone)]
pub struct VesselClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub Coord: u32,
    pub Height: i32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask: u32,
    pub IsAnimAttached: u32,
    pub IsFalling: u32,
    pub Riser: i32,
    pub Strength: i16,
    pub StubTypeObj: ObjectTypeClass,
    pub EnterCellResult: MoveType,
    pub DamageResult: ResultType,
    pub MarkCalls: i32,
    pub MarkForRedrawCalls: i32,
    pub LimboCalls: i32,
    pub UnlimboCalls: i32,
    pub DetachAllCalls: i32,
    pub UnselectAllCalls: i32,
    pub HiddenCalls: i32,
    pub PerCellCalls: i32,
    pub LastPerCell: PCPType,
    pub FireOutCalls: i32,
    pub SelectCalls: i32,
    pub TakeDamageCalls: i32,
    pub LastDamage: i32,
    pub LastDamageWarhead: WarheadType,
    pub LastDamageSource: *mut TechnoClass,
    pub House: *mut HouseClass,
    pub Type: *mut TechnoTypeClass,
    pub RiskValue: i32,
}
impl VesselClass {
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        TechnoClass::construct_1(this as *mut TechnoClass, x);
    }
}
impl Default for VesselClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: VesselClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub type BuildingType = u32;
pub const BuildingType_STRUCT_MSLO: BuildingType = 42;
#[repr(C)]
#[derive(Clone)]
pub struct BuildingClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub Coord: u32,
    pub Height: i32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask: u32,
    pub IsAnimAttached: u32,
    pub IsFalling: u32,
    pub Riser: i32,
    pub Strength: i16,
    pub StubTypeObj: ObjectTypeClass,
    pub EnterCellResult: MoveType,
    pub DamageResult: ResultType,
    pub MarkCalls: i32,
    pub MarkForRedrawCalls: i32,
    pub LimboCalls: i32,
    pub UnlimboCalls: i32,
    pub DetachAllCalls: i32,
    pub UnselectAllCalls: i32,
    pub HiddenCalls: i32,
    pub PerCellCalls: i32,
    pub LastPerCell: PCPType,
    pub FireOutCalls: i32,
    pub SelectCalls: i32,
    pub TakeDamageCalls: i32,
    pub LastDamage: i32,
    pub LastDamageWarhead: WarheadType,
    pub LastDamageSource: *mut TechnoClass,
    pub House: *mut HouseClass,
    pub Type: *mut TechnoTypeClass,
    pub RiskValue: i32,
    pub Class: *mut BuildingTypeClass,
    pub StructId: i32,
}
impl BuildingClass {
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        TechnoClass::construct_1(this as *mut TechnoClass, x);
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).StructId).write(-1_i32);
    }
    pub unsafe fn operator_eq(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).StructId) == (rvalue));
    }
}
impl Default for BuildingClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct UnitClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub Coord: u32,
    pub Height: i32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask: u32,
    pub IsAnimAttached: u32,
    pub IsFalling: u32,
    pub Riser: i32,
    pub Strength: i16,
    pub StubTypeObj: ObjectTypeClass,
    pub EnterCellResult: MoveType,
    pub DamageResult: ResultType,
    pub MarkCalls: i32,
    pub MarkForRedrawCalls: i32,
    pub LimboCalls: i32,
    pub UnlimboCalls: i32,
    pub DetachAllCalls: i32,
    pub UnselectAllCalls: i32,
    pub HiddenCalls: i32,
    pub PerCellCalls: i32,
    pub LastPerCell: PCPType,
    pub FireOutCalls: i32,
    pub SelectCalls: i32,
    pub TakeDamageCalls: i32,
    pub LastDamage: i32,
    pub LastDamageWarhead: WarheadType,
    pub LastDamageSource: *mut TechnoClass,
    pub House: *mut HouseClass,
    pub Type: *mut TechnoTypeClass,
    pub RiskValue: i32,
    pub Dummy: u8,
}
impl UnitClass {
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        TechnoClass::construct_1(this as *mut TechnoClass, x);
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

pub type ImpactType = u8;
pub const ImpactType_IMPACT_NONE: ImpactType = 0;
pub const ImpactType_IMPACT_NORMAL: ImpactType = 1;
pub const ImpactType_IMPACT_EDGE: ImpactType = 2;
#[repr(C)]
#[derive(Clone)]
pub struct FlyClass {
    SpeedAccum: u32,
    SpeedAdd: MPHType,
}
impl FlyClass {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).SpeedAccum).write(0_u32);
        (&raw mut (*this).SpeedAdd).write(0_u8);
    }
    pub unsafe fn Fly_Speed(this: *mut Self, mut speed: i32, mut maximum: MPHType) {
        (*this).SpeedAdd = ((unsafe {
            let _lvalue: i32 = (maximum as i32);
            let mut _rvalue: fixed = std::mem::zeroed();
            fixed::construct_2(&raw mut _rvalue, speed, 256);
            operator_mul_21(_lvalue, &mut _rvalue)
        }) as MPHType);
    }
    pub unsafe fn Physics(this: *mut Self, coord: *mut u32, mut facing: u8) -> ImpactType {
        if (((*this).SpeedAdd as i32) != (MPHType_MPH_IMMOBILE as i32)) {
            let mut actual: i32 = (((*this).SpeedAdd as i32) + ((*this).SpeedAccum as i32));
            let mut quot: i32 = ((actual) / ((256) / (24)));
            let mut rem: i32 = ((actual) % ((256) / (24)));
            (*this).SpeedAccum = (rem as u32);
            actual -= rem;
            let mut old: u32 = (*coord);
            if (quot != 0) {
                let mut newcoord: u32 = 0_u32;
                newcoord = (unsafe { Coord_Move_61((*coord), facing, (actual as u16)) });
                if ((newcoord) == (*coord)) {
                    return (ImpactType_IMPACT_NONE);
                }
                (*coord) = newcoord;
                if (((newcoord) & (2147516416_u32)) != 0) {
                    (*coord) = old;
                    return (ImpactType_IMPACT_EDGE);
                }
                return (ImpactType_IMPACT_NORMAL);
            }
        }
        return (ImpactType_IMPACT_NONE);
    }
    pub unsafe fn Get_Speed(this: *const Self) -> MPHType {
        return ((*this).SpeedAdd);
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct FuseClass {
    pub Timer: u8,
    pub Arming: u8,
    pub HeadTo: u32,
    pub Proximity: i16,
}
impl FuseClass {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Timer).write(0_u8);
        (&raw mut (*this).Arming).write(0_u8);
        (&raw mut (*this).HeadTo).write(0_u32);
        (&raw mut (*this).Proximity).write(0_i16);
    }
    pub unsafe fn Arm_Fuse(
        this: *mut Self,
        mut location: u32,
        mut target: u32,
        mut timeto: i32,
        mut arming: i32,
    ) {
        timeto = (unsafe { max_18(timeto, arming) });
        (*this).Timer = ((unsafe { min_17(timeto, 255) }) as u8);
        (*this).Arming = ((unsafe { min_17(arming, 255) }) as u8);
        (*this).HeadTo = target;
        (*this).Proximity = ((unsafe { Distance_50(location, target) }) as i16);
    }
    pub unsafe fn Fuse_Checkup(this: *mut Self, mut newlocation: u32) -> bool {
        let mut proximity: i32 = 0_i32;
        if ((*this).Timer != 0) {
            (*this).Timer.postfix_dec();
        }
        if ((*this).Arming != 0) {
            (*this).Arming.postfix_dec();
        } else {
            if !((*this).Timer != 0) {
                return (true);
            }
            proximity = (unsafe { Distance_50(newlocation, (*this).HeadTo) });
            if ((proximity) < (16)) {
                return (true);
            }
            if ((proximity) < (256)) && ((proximity) > ((*this).Proximity as i32)) {
                return (true);
            }
            (*this).Proximity = (proximity as i16);
        }
        return (false);
    }
    pub unsafe fn Fuse_Target(this: *mut Self) -> u32 {
        return ((*this).HeadTo);
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AnimPoolClass {
    pub AllocateCalls: i32,
    pub FreeCalls: i32,
    pub FreeAllCalls: i32,
}
impl Default for AnimPoolClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AnimPoolClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct FrameTimerClass {}
impl FrameTimerClass {
    pub unsafe fn operator_call(this: *const Self) -> u64 {
        return ((*Frame_71_get_mut()) as u64);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CDTimerClass_FrameTimerClass_ {
    TimerObj: FrameTimerClass,
    DelayTime: u64,
    Started: u64,
    WasStarted: bool,
}
impl CDTimerClass_FrameTimerClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut set: u64) {
        (&raw mut (*this).TimerObj).write(<FrameTimerClass>::default());
        (&raw mut (*this).DelayTime).write(set);
        (&raw mut (*this).Started).write(
            (unsafe { FrameTimerClass::operator_call(&raw const (*this).TimerObj) })
                .wrapping_sub(0_u64),
        );
        (&raw mut (*this).WasStarted).write(false);
    }
    pub unsafe fn construct_2(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).TimerObj).write(<FrameTimerClass>::default());
        (&raw mut (*this).DelayTime).write(0_u64);
        (&raw mut (*this).Started).write(0_u64);
        (&raw mut (*this).WasStarted).write(false);
    }
    pub unsafe fn Value(this: *const Self) -> u64 {
        let mut remain: u64 = (*this).DelayTime;
        if (((*this).Started) != (4294967295_u64)) {
            let mut value: u64 =
                (unsafe { FrameTimerClass::operator_call(&raw const (*this).TimerObj) })
                    .wrapping_sub((*this).Started);
            if ((value) < (remain)) {
                return ((remain).wrapping_sub(value));
            }
            return ((0) as u64);
        }
        return (remain);
    }
    pub unsafe fn to_u64(this: *const Self) -> u64 {
        return (unsafe { CDTimerClass_FrameTimerClass_::Value(this) });
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct StageClass {
    pub Stage: u32,
    pub Timer: CDTimerClass_FrameTimerClass_,
    pub Rate: i32,
}
impl StageClass {
    pub unsafe fn construct_default(this: *mut Self) {
        (&raw mut (*this).Stage).write(0_u32);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).Timer, 0_u64);
        (&raw mut (*this).Rate).write(0);
    }
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        (&raw mut (*this).Stage).write(0_u32);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).Timer, x);
        (&raw mut (*this).Rate).write(0);
    }
    pub unsafe fn Fetch_Stage(this: *const Self) -> i32 {
        return (((*this).Stage) as i32);
    }
    pub unsafe fn Fetch_Timer(this: *const Self) -> u64 {
        return (unsafe { CDTimerClass_FrameTimerClass_::Value(&raw const (*this).Timer) });
    }
    pub unsafe fn Fetch_Rate(this: *const Self) -> i32 {
        return ((*this).Rate);
    }
    pub unsafe fn Set_Stage(this: *mut Self, mut stage: i32) {
        (*this).Stage = (stage as u32);
    }
    pub unsafe fn Set_Rate(this: *mut Self, mut rate: i32) {
        (*this).Timer = {
            let mut __v: CDTimerClass_FrameTimerClass_ =
                std::mem::zeroed();
            CDTimerClass_FrameTimerClass_::construct_1(&raw mut __v, (rate as u64));
            __v
        };
        (*this).Rate = rate;
    }
    pub unsafe fn AI(this: *mut Self) {}
    pub unsafe fn About_To_Change(this: *const Self) -> bool {
        return (((unsafe { CDTimerClass_FrameTimerClass_::to_u64(&raw const (*this).Timer) })
            == (0_u64))
            && (((*this).Rate) != (0)));
    }
    pub unsafe fn Graphic_Logic(this: *mut Self) -> bool {
        if (unsafe { StageClass::About_To_Change((this).cast_const()) }) {
            (*this).Stage.postfix_inc();
            (*this).Timer = {
                let mut __v: CDTimerClass_FrameTimerClass_ =
                    std::mem::zeroed();
                CDTimerClass_FrameTimerClass_::construct_1(&raw mut __v, ((*this).Rate as u64));
                __v
            };
            return (true);
        }
        return (false);
    }
}
impl Default for StageClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: StageClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SmudgeClass {
    pub Type: SmudgeType,
    pub Coord: u32,
}
impl SmudgeClass {
pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Type).write(SmudgeType_SMUDGE_NONE);
        (&raw mut (*this).Coord).write(0_u32);
    }
pub unsafe fn construct_2(this: *mut Self, mut type_: SmudgeType, mut coord: u32) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).Coord).write(coord);
        (*CtorCalls_109_get_mut()).postfix_inc();
        (*LastType_110_get_mut()) = type_;
        (*LastCoord_111_get_mut()) = coord;
    }
pub unsafe fn operator_new(mut _a0: usize) -> *mut c_void {
        (*AllocateCalls_107_get_mut()).postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*SMUDGE_POOL_SLOTS_185_get_mut()))
            {
                'for_body: {
                    if !((*SmudgeSlotUsed_187_get_mut())
                        [(i) as usize])
                    {
                        (*SmudgeSlotUsed_187_get_mut())
                            [(i) as usize] = true;
                        return ((*SmudgeStorage_186_get_mut())
                            [(i) as usize]
                            .as_mut_ptr() as *mut c_void);
                    }
                }
                i.postfix_inc();
            }
        }
        return std::ptr::null_mut();
    }
pub unsafe fn operator_delete(mut ptr: *mut c_void) {
        (*FreeCalls_108_get_mut()).postfix_inc();
        if (ptr).is_null() {
            return;
        }
        let mut raw_: *const u8 = (ptr as *const u8);
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*SMUDGE_POOL_SLOTS_185_get_mut()))
            {
                'for_body: {
                    if ((raw_)
                        == (((*SmudgeStorage_186_get_mut())
                            [(i) as usize]
                            .as_mut_ptr() as *const u8)))
                    {
                        (*SmudgeSlotUsed_187_get_mut())
                            [(i) as usize] = false;
                    }
                }
                i.postfix_inc();
            }
        }
    }
pub unsafe fn Reset() {
        (*AllocateCalls_107_get_mut()) = 0;
        (*FreeCalls_108_get_mut()) = 0;
        (*CtorCalls_109_get_mut()) = 0;
        (*LastType_110_get_mut()) = SmudgeType_SMUDGE_NONE;
        (*LastCoord_111_get_mut()) = 0_u32;
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*SMUDGE_POOL_SLOTS_185_get_mut()))
            {
                'for_body: {
                    (*SmudgeSlotUsed_187_get_mut())
                        [(i) as usize] = false;
                }
                i.postfix_inc();
            }
        }
    }
pub unsafe fn LiveCount() -> i32 {
        let mut n: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*SMUDGE_POOL_SLOTS_185_get_mut()))
            {
                'for_body: {
                    if (*SmudgeSlotUsed_187_get_mut())
                        [(i) as usize]
                    {
                        n.postfix_inc();
                    }
                }
                i.postfix_inc();
            }
        }
        return (n);
    }
}
pub type BenchType = i32;
pub const BenchType_BENCH_ANIMS: BenchType = 0;
pub unsafe fn BStart_114(mut bench: BenchType) {}
pub unsafe fn BEnd_115(mut bench: BenchType) {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct FILETIME {
    pub dwLowDateTime: u64,
    pub dwHighDateTime: u64,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct OptionsClass {
    pub Normalize_Delay_Calls: i32,
}
impl OptionsClass {
    pub unsafe fn Normalize_Delay(this: *const Self, mut delay: i32) -> i32 {
        (*(this as *mut OptionsClass))
            .Normalize_Delay_Calls
            .postfix_inc();
        if (delay != 0) {
            if ((delay) < (5)) {
                delay = (*_adjust_116_get_mut())
                    [((delay) - (1)) as usize]
                    [(*GameSpeed_113_get_mut()) as usize];
            } else {
                delay = (((delay) * (8))
                    / ((*GameSpeed_113_get_mut()) + (1)));
            }
        }
        return (delay);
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _adjust_116_SyncCell<T>(T);
impl<T> std::ops::Deref for _adjust_116_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _adjust_116_SyncCell<T> {}
unsafe impl<T> Send for _adjust_116_SyncCell<T> {}

unsafe fn __static_init__adjust_116() -> _adjust_116_SyncCell<[[i32; 8]; 4]> {
    _adjust_116_SyncCell(unsafe { 
    [
        [2, 2, 1, 1, 1, 1, 1, 1],
        [3, 3, 3, 2, 2, 2, 1, 1],
        [5, 4, 4, 3, 3, 2, 2, 1],
        [7, 6, 5, 4, 4, 4, 3, 2],
    ]

    })
}

/// The static, initialised exactly once.
pub static _adjust_116: std::sync::OnceLock<_adjust_116_SyncCell<[[i32; 8]; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _adjust_116_get() -> &'static [[i32; 8]; 4] {
    &_adjust_116.get_or_init(|| unsafe { __static_init__adjust_116() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _adjust_116_get_mut() -> &'static mut [[i32; 8]; 4] {
    let cell = _adjust_116.get_or_init(|| unsafe { __static_init__adjust_116() });
    &mut (*(cell as *const _adjust_116_SyncCell<[[i32; 8]; 4]> as *mut _adjust_116_SyncCell<[[i32; 8]; 4]>)).0
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ColorRemapClass {
    pub RemapTable: *const c_void,
}
impl Default for ColorRemapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ColorRemapClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub type PlayerColorType = u32;
pub const PlayerColorType_PCOLOR_GOLD: PlayerColorType = 0;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AnimTypeHeap {}
#[repr(C)]
#[derive(Clone)]
pub struct AnimClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub Coord: u32,
    pub Height: i32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask: u32,
    pub IsAnimAttached: u32,
    pub IsFalling: u32,
    pub Riser: i32,
    pub Strength: i16,
    pub StubTypeObj: ObjectTypeClass,
    pub EnterCellResult: MoveType,
    pub DamageResult: ResultType,
    pub MarkCalls: i32,
    pub MarkForRedrawCalls: i32,
    pub LimboCalls: i32,
    pub UnlimboCalls: i32,
    pub DetachAllCalls: i32,
    pub UnselectAllCalls: i32,
    pub HiddenCalls: i32,
    pub PerCellCalls: i32,
    pub LastPerCell: PCPType,
    pub FireOutCalls: i32,
    pub SelectCalls: i32,
    pub TakeDamageCalls: i32,
    pub LastDamage: i32,
    pub LastDamageWarhead: WarheadType,
    pub LastDamageSource: *mut TechnoClass,

    pub Stage: StageClass,
    pub Class: CCPtr_AnimTypeClass_,
    pub xObject: i32,
    pub SortTarget: i32,
    pub OwnerHouse: HousesType,
    pub Loops: c_char,
    pub IsToDelete: u32,
    pub IsBrandNew: u32,
    pub IsInvisible: u32,
    pub VisibleFlags: u32,
    pub Delay: i32,
    pub Accum: fixed,
    pub AttachLayer: LayerType,
    pub VirtualAnimTarget: i32,
    pub KillTime: u64,
    pub SaveLoadPadding: [u8; 24],
}
impl AnimClass {
pub unsafe fn construct_2(
        this: *mut Self,
        mut animnum: AnimType,
        mut coord: u32,
        mut timedelay: u8,
        mut loop_: c_char,
    ) {
        ObjectClass::construct_2(this as *mut ObjectClass, RTTIType_RTTI_ANIM, unsafe { AnimPoolClass::ID(&raw const (*Anims_106_get_mut()), this) });
        StageClass::construct_default(&raw mut (*this).Stage);
        (&raw mut (*this).Class).write(
            (unsafe {
                AnimTypeHeap::Ptr(
                    &raw const (*AnimTypes_119_get_mut()),
                    (animnum as i32),
                )
            }),
        );
        (&raw mut (*this).xObject).write((0 as i32));
        (&raw mut (*this).SortTarget).write((0 as i32));
        (&raw mut (*this).OwnerHouse).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).Loops).write((1 as c_char));
        (&raw mut (*this).IsToDelete).write((false as u32));
        (&raw mut (*this).IsBrandNew).write((true as u32));
        (&raw mut (*this).IsInvisible).write((false as u32));
        (&raw mut (*this).VisibleFlags).write(0_u32);
        (&raw mut (*this).Delay).write((timedelay as i32));
        fixed::construct_1(&raw mut (*this).Accum, 0);
        (&raw mut (*this).AttachLayer).write(LayerType_LAYER_NONE);
        (&raw mut (*this).VirtualAnimTarget).write(0_i32);
        (&raw mut (*this).KillTime).write(0_u64);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 24]);
        if (((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) })).Stages)
            == (-1_i32))
        {
            (*IsTheaterShape_112_get_mut()) =
                ((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) }))
                    .IsTheater
                    != 0);
            ((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .Stages) = (unsafe {
                Get_Build_Frame_Count_120(
                    (unsafe {
                        AnimTypeClass::Get_Image_Data(
                            &raw const (*(unsafe {
                                CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class)
                            })
                            .cast_const()),
                        )
                    }),
                )
            });
            (*IsTheaterShape_112_get_mut()) = false;
        }
        if (((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .LoopEnd)
            == (-1_i32))
        {
            ((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .LoopEnd) =
                (*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) }))
                    .Stages;
        }
        if ((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .IsNormalized
            != 0)
        {
            (unsafe {
                let _rate: i32 = (unsafe {
                    OptionsClass::Normalize_Delay(
                        &raw const (*Options_117_get_mut()),
                        (*(unsafe {
                            CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class)
                        }))
                        .Delay,
                    )
                });
                StageClass::Set_Rate(&raw mut (*this).Stage, _rate)
            });
        } else {
            (unsafe {
                let _rate: i32 =
                    (*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) }))
                        .Delay;
                StageClass::Set_Rate(&raw mut (*this).Stage, _rate)
            });
        }
        (unsafe { StageClass::Set_Stage(&raw mut (*this).Stage, 0) });
        if ((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .IsGroundLayer
            != 0)
        {
            (*this).Height = (anon_86_FLIGHT_LEVEL as i32);
        }
        (unsafe { ObjectClass::Unlimbo(this as *mut ObjectClass, coord, (anon_16_DIR_N as u8)) });
        (*this).VisibleFlags = (-1_i32 as u32);
        if (((unsafe { AnimClass::to_AnimType(&raw const (*this)) }) as i32)
            == (AnimType_ANIM_LZ_SMOKE as i32))
        {
            (unsafe {
                MapClass::Sight_From(
                    &raw mut (*Map_84_get_mut()),
                    (unsafe { Coord_Cell_49(coord) }),
                    (((*Rule_74_get_mut()).DropZoneRadius)
                        / (256)),
                    (*PlayerPtr_76_get_mut()),
                    false,
                )
            });
        }
        if (((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) })).Loops)
            >= (0))
        {
            (*this).Loops = (((unsafe { max_18((loop_ as i32), 1) })
                * ((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) }))
                    .Loops)) as c_char);
            (*this).Loops = ((unsafe { max_18(((*this).Loops as i32), 1) }) as c_char);
        } else {
            (*this).Loops =
                ((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) }))
                    .Loops as c_char);
        }
        if !((*this).Delay != 0) {
            (unsafe { AnimClass::Start(this) });
        }
        if (((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .VirtualAnim as i32)
            != (AnimType_ANIM_NONE as i32))
        {
            let mut virtual_anim: *mut AnimClass = {
                let mut __p: *mut AnimClass = (AnimClass::operator_new_5(std::mem::size_of::<AnimClass>()) as *mut AnimClass);
                if !__p.is_null() { AnimClass::construct_2(
                    __p,
                    (*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) }))
                        .VirtualAnim,
                    (*this).Coord,
                    timedelay,
                    loop_,
                ); }
                __p
            };
            if !((virtual_anim).is_null()) {
                (unsafe { AnimClass::Make_Invisible(&raw mut (*virtual_anim)) });
                (*this).VirtualAnimTarget =
                    (unsafe { AbstractClass::As_Target(&raw const (*(virtual_anim as *mut AbstractClass))) });
            } else {
                (*this).VirtualAnimTarget = (0 as i32);
            }
        } else {
            (*this).VirtualAnimTarget = (0 as i32);
        }
    }
pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        ObjectClass::construct_1(this as *mut ObjectClass, x);
        StageClass::construct_1(&raw mut (*this).Stage, x);
        CCPtr_AnimTypeClass_::construct_1(&raw mut (*this).Class, x);
        (&raw mut (*this).xObject).write(0_i32);
        (&raw mut (*this).SortTarget).write(0_i32);
        (&raw mut (*this).OwnerHouse).write((0 as c_char));
        (&raw mut (*this).Loops).write((0 as c_char));
        (&raw mut (*this).IsToDelete).write(0_u32);
        (&raw mut (*this).IsBrandNew).write(0_u32);
        (&raw mut (*this).IsInvisible).write(0_u32);
        (&raw mut (*this).VisibleFlags).write(0_u32);
        (&raw mut (*this).Delay).write(0_i32);
        
        (&raw mut (*this).AttachLayer).write((0 as c_char));
        (&raw mut (*this).VirtualAnimTarget).write(0_i32);
        (&raw mut (*this).KillTime).write(0_u64);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 24]);
    }
pub unsafe fn to_AnimType(this: *const Self) -> AnimType {
        return (*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) })).Type;
    }
pub unsafe fn operator_new_6(
        mut _a0: usize,
        mut ptr: *mut c_void,
    ) -> *mut c_void {
        return (ptr);
    }
pub unsafe fn Make_Invisible(this: *mut Self) {
        (*this).IsInvisible = (true as u32);
    }
pub unsafe fn Make_Visible(this: *mut Self) {
        (*this).IsInvisible = (false as u32);
    }
pub unsafe fn Kill_At(this: *mut Self, mut kill_time: u64) {
        (*this).KillTime = kill_time;
    }
pub unsafe fn Get_Visible_Flags(this: *const Self) -> u32 {
        return if (((*this).Delay) == (0)) {
            (*this).VisibleFlags
        } else {
            0_u32
        };
    }
pub unsafe fn Sort_Y(&self) -> u32 {
        ();
        ();
        if ((self.xObject) != (0 as i32)) {
            return (unsafe {
                Coord_Add_34(
                    (unsafe {
                        ObjectClass::Sort_Y(
                            &raw const (*(unsafe { As_Object_123(self.xObject, true) })
                                .cast_const()),
                        )
                    }),
                    65536_u32,
                )
            });
        }
        if (unsafe { Target_Legal_121(self.SortTarget) }) {
            let obj: *mut ObjectClass = (unsafe { As_Object_123(self.SortTarget, true) });
            if (!(obj).is_null()) && ((*obj).IsActive != 0) {
                return (unsafe {
                    Coord_Add_34(
                        (unsafe { ObjectClass::Sort_Y(&raw const (*(obj).cast_const())) }),
                        65536_u32,
                    )
                });
            }
        }
        if (((unsafe { AnimClass::to_AnimType(&raw const (*(self as *const AnimClass))) }) as i32)
            == (AnimType_ANIM_MOVE_FLASH as i32))
        {
            return (unsafe {
                Coord_Add_34(
                    (unsafe { self.Center_Coord() }),
                    (unsafe { XYP_COORD_28(0, -24_i32) }),
                )
            });
        }
        if ((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class) }))
            .IsGroundLayer
            != 0)
            || (((unsafe { AnimClass::to_AnimType(&raw const (*(self as *const AnimClass))) })
                as i32)
                == (AnimType_ANIM_LZ_SMOKE as i32))
        {
            return (unsafe {
                Coord_Add_34(
                    (unsafe { self.Center_Coord() }),
                    (unsafe { XYP_COORD_28(0, 14) }),
                )
            });
        }
        return (self.Coord);
    }
pub unsafe fn Center_Coord(&self) -> u32 {
        ();
        ();
        if ((self.xObject) != (0 as i32)) {
            return (unsafe {
                let _coord1: u32 = self.Coord;
                let _coord2: u32 = (unsafe {
                    ObjectClass::Target_Coord(
                        &raw const (*(unsafe { As_Object_123(self.xObject, true) }).cast_const()),
                    )
                });
                Coord_Add_34(_coord1, _coord2)
            });
        }
        return (self.Coord);
    }
pub unsafe fn Render(this: *mut Self, forced: bool) -> bool {
        ();
        ();
        if ((*this).Delay != 0) {
            return (false);
        }
        if (*(unsafe {
            MapClass::operator_index_2(
                &raw mut (*Map_84_get_mut()),
                (unsafe { (*(this).cast_const()).Center_Coord() }),
            )
        }))
        .IsVisible
        {
            (*(this as *mut ObjectClass)).IsToDisplay = (true as u32);
        }
        return (unsafe { ObjectClass::Render(this as *const ObjectClass, forced) });
    }
pub unsafe fn Draw_It(&self, mut x: i32, mut y: i32, window: WindowNumberType) {
        ();
        ();
        let render_legacy: bool = (!(self.IsInvisible != 0))
            && ((((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class) }))
                .VirtualAnim as i32)
                == (AnimType_ANIM_NONE as i32))
                || ((window as i32) != (WindowNumberType_WINDOW_VIRTUAL as i32)));
        let render_virtual: bool = (unsafe { Target_Legal_121(self.VirtualAnimTarget) })
            && ((window as i32) == (WindowNumberType_WINDOW_VIRTUAL as i32));
        if render_legacy {
            (unsafe { BStart_114(BenchType_BENCH_ANIMS) });
            (*IsTheaterShape_112_get_mut()) =
                ((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class) }))
                    .IsTheater
                    != 0);
            let shapefile: *const c_void =
                (unsafe { ObjectClass::Get_Image_Data((self as *const AnimClass) as *const ObjectClass) });
            if !((shapefile).is_null()) {
                let mut transtable: *const c_void = std::ptr::null();
                let shapenum: i32 =
                    (((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class) }))
                        .Start)
                        + (unsafe { StageClass::Fetch_Stage(&raw const self.Stage) }));
                let mut remap: *const c_void = std::ptr::null();
                let mut flags: i32 = ((32) | (16));
                let mut alt: bool = false;
                let mut width: i32 = 0;
                let mut height: i32 = 0;
                'switch: {
                    match {
                        ((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class) }))
                            .Type as i32)
                    } {
                        __v if __v == (AnimType_ANIM_ATOM_BLAST as i32) => {
                            transtable =
                                ((*UnitShadow_81_get_mut())
                                    .as_mut_ptr()
                                    as *const c_void);
                            break 'switch;
                        }
                        __v if __v == (AnimType_ANIM_FLAG as i32) => {
                            x += (((24) / (2)) - (2));
                            y += ((((3) * (24)) / (4))
                                - (unsafe { Get_Build_Frame_Height_128(shapefile) }));
                            transtable =
                                ((*UnitShadow_81_get_mut())
                                    .as_mut_ptr()
                                    as *const c_void);
                            alt = true;
                            break 'switch;
                        }
                        __v if __v == (AnimType_ANIM_BEACON_VIRTUAL as i32) => {
                            width = 29;
                            height = 39;
                            flags = (((flags) | (64)) | (1024));
                            break 'switch;
                        }
                        _ => {}
                    }
                };
                if ((transtable).is_null())
                    && ((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class) }))
                        .IsWhiteTrans
                        != 0)
                {
                    transtable =
                        ((*WhiteTranslucentTable_83_get_mut())
                            .as_mut_ptr() as *const c_void);
                }
                if ((transtable).is_null())
                    && ((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class) }))
                        .IsTranslucent
                        != 0)
                {
                    transtable =
                        ((*TranslucentTable_82_get_mut())
                            .as_mut_ptr() as *const c_void);
                }
                if alt {
                    flags = ((flags) | (256));
                    if ((self.OwnerHouse as i32) != (HousesType_HOUSE_NONE as i32)) {
                        remap = (unsafe {
                            HouseClass::Remap_Table(
                                &raw const (*(unsafe { HouseClass::As_Pointer(self.OwnerHouse) })
                                    .cast_const()),
                                false,
                            )
                        });
                    } else {
                        remap = (*ColorRemaps_118_get_mut())
                            [(PlayerColorType_PCOLOR_GOLD) as usize]
                            .RemapTable;
                    }
                }
                if !((transtable).is_null()) {
                    flags = ((flags) | (4096));
                }
                if ((window as i32) == (WindowNumberType_WINDOW_VIRTUAL as i32))
                    || ((unsafe { StageClass::Fetch_Stage(&raw const self.Stage) })
                        < ((*(unsafe {
                            CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .Stages))
                {
                    (unsafe {
                        let _object: *const ObjectClass = (self as *const AnimClass) as *const ObjectClass;
                        let _virtualscale: i64 = ((*(unsafe {
                            CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .VirtualScale as i64);
                        CC_Draw_Shape_129(
                            _object,
                            shapefile,
                            shapenum,
                            x,
                            y,
                            window,
                            flags,
                            remap,
                            transtable,
                            (anon_16_DIR_N as u8),
                            _virtualscale,
                            width,
                            height,
                        )
                    });
                }
            }
            (*IsTheaterShape_112_get_mut()) = false;
            (unsafe { BEnd_115(BenchType_BENCH_ANIMS) });
        }
        if render_virtual {
            let virtual_anim: *mut AnimClass =
                (unsafe { As_Animation_122(self.VirtualAnimTarget, true) });
            (unsafe { AnimClass::Make_Visible(&raw mut (*virtual_anim)) });
            (unsafe { (*(virtual_anim).cast_const()).Draw_It(x, y, window) });
            (unsafe { AnimClass::Make_Invisible(&raw mut (*virtual_anim)) });
        }
    }
pub unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        ();
        ();
        if (unsafe { ObjectClass::Mark((self as *mut AnimClass) as *mut ObjectClass, mark) }) {
            (unsafe {
                let _cell: i16 = (unsafe { Coord_Cell_49((unsafe { self.Center_Coord() })) });
                let _list: *const i16 = (unsafe { self.Overlap_List() });
                DisplayClass::Refresh_Cells(&raw mut (*(Map_84_get_mut() as *mut MapClass as *mut DisplayClass)),
                    _cell,
                    _list,
                )
            });
            return (true);
        }
        return (false);
    }
pub unsafe fn Overlap_List(&self) -> *const i16 {
        ();
        ();
        if (self.IsToDelete != 0) {
            return (*_list_127_get_mut()).as_ptr();
        }
        if (((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class) })).Type
            as i32)
            == (AnimType_ANIM_ATOM_BLAST as i32))
        {
            return (*OverlapAtom_125_get_mut()).as_ptr();
        }
        if (((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class) })).Type
            as i32)
            == (AnimType_ANIM_FLAG as i32))
        {
            return (*OverlapFlag_126_get_mut()).as_ptr();
        }
        return (unsafe {
            let _coord: u32 = (unsafe { self.Center_Coord() });
            let _maxsize: i32 =
                (*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class) })).Size;
            Coord_Spillage_List_66(_coord, _maxsize)
        });
    }
    pub unsafe fn destroy(this: *mut Self) {
        if (*GameActive_72_get_mut()) {
            if (unsafe { Target_Legal_121((*this).xObject) }
                && !(unsafe { As_Object_123((*this).xObject, true) }).is_null())
            {
                let to: *mut ObjectClass = (unsafe { As_Object_123((*this).xObject, true) });
                (unsafe {
                    DisplayClass::Remove(
                        &raw mut (*(Map_84_get_mut() as *mut MapClass as *mut DisplayClass)),
                        this as *const ObjectClass,
                        (unsafe { (*(this).cast_const()).In_Which_Layer() }),
                    )
                });
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe { AnimPoolClass::Count(&raw const (*Anims_106_get_mut())) }))
                {
                    'for_body: {
                        let other: *mut AnimClass = (unsafe {
                            AnimPoolClass::Ptr(&raw const (*Anims_106_get_mut()), index)
                        });
                        if ((other) != (this)) && (((*other).xObject) == ((*this).xObject)) {
                            break 'loop_;
                        }
                    }
                    index.postfix_inc();
                }
                if ((index)
                    == (unsafe { AnimPoolClass::Count(&raw const (*Anims_106_get_mut())) }))
                {
                    (unsafe { ObjectClass::Fire_Out(to) });
                    if (((unsafe { ObjectClass::In_Which_Layer(&raw const (*to)) }) as i32)
                        == (LayerType_LAYER_GROUND as i32))
                    {
                        (unsafe { ObjectClass::Mark(to, MarkType_MARK_OVERLAP_UP) });
                    }
                    (*to).IsAnimAttached = (false as u32);
                    if (((unsafe { ObjectClass::In_Which_Layer(&raw const (*to)) }) as i32)
                        == (LayerType_LAYER_GROUND as i32))
                    {
                        (unsafe { ObjectClass::Mark(to, MarkType_MARK_OVERLAP_DOWN) });
                    }
                }
                (*this).Coord = (unsafe {
                    Coord_Add_34(
                        ObjectClass::Center_Coord(&raw const (*to)),
                        (*this).Coord,
                    )
                });
                (*this).xObject = (0 as i32);
            }
            (unsafe { ObjectClass::Limbo(this as *mut ObjectClass) });
        }
        (*this).xObject = (0 as i32);
        (unsafe {
            CCPtr_AnimTypeClass_::operator_assign_10(&raw mut (*this).Class, std::ptr::null_mut())
        });
        (*this).ID = -1;    }
pub unsafe fn Occupy_List(&self, _a0: bool) -> *const i16 {
        ();
        ();
        return ((*_simple_124_get_mut()).as_mut_ptr())
            .cast_const();
    }
pub unsafe fn Init() {
        (unsafe {
            AnimPoolClass::Free_All(
                &raw mut (*Anims_106_get_mut()),
            )
        });
    }
pub unsafe fn operator_new_5(mut _a0: usize) -> *mut c_void {
        let mut ptr: *mut c_void = (unsafe {
            AnimPoolClass::Allocate(
                &raw mut (*Anims_106_get_mut()),
            )
        });
        if !((ptr).is_null()) {
            (unsafe { AbstractClass::Set_Active(&raw mut (*(ptr as *mut AbstractClass))) });
        } else {
            (unsafe { GlyphX_Debug_Print_132(c"AnimClass::operator new FAILED".as_ptr()) });
        }
        return (ptr);
    }
pub unsafe fn operator_delete(mut ptr: *mut c_void) {
        if !((ptr).is_null()) {
            (*(ptr as *mut AnimClass)).IsActive = (false as u32);
        }
        (unsafe {
            AnimPoolClass::Free(
                &raw mut (*Anims_106_get_mut()),
                (ptr as *mut AnimClass),
            )
        });
    }
pub unsafe fn AI(&mut self) {
        ();
        ();
        (unsafe {
            let _cell: i16 = (unsafe { Coord_Cell_49((unsafe { self.Center_Coord() })) });
            let _list: *const i16 = (unsafe { self.Overlap_List() });
            DisplayClass::Refresh_Cells(&raw mut (*(Map_84_get_mut() as *mut MapClass as *mut DisplayClass)),
                _cell,
                _list,
            )
        });
        if (((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class) })).Type
            as i32)
            == (AnimType_ANIM_LZ_SMOKE as i32))
            && (unsafe {
                CellClass::Cell_Building(
                    &raw const (*(unsafe {
                        MapClass::operator_index_2(
                            &raw mut (*Map_84_get_mut()),
                            (unsafe { self.Center_Coord() }),
                        )
                    })),
                )
            })
        {
            self.IsToDelete = (true as u32);
        }
        if (((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class) })).Type
            as i32)
            >= (AnimType_ANIM_CORPSE1 as i32))
            && (((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class) })).Type
                as i32)
                <= (AnimType_ANIM_CORPSE3 as i32))
        {
            let land: LandType = (unsafe {
                CellClass::Land_Type(
                    &raw const (*(unsafe {
                        MapClass::operator_index_2(
                            &raw mut (*Map_84_get_mut()),
                            (unsafe { self.Center_Coord() }),
                        )
                    })),
                )
            });
            if (((land as i32) == (LandType_LAND_ROCK as i32))
                || ((land as i32) == (LandType_LAND_WATER as i32)))
                || ((land as i32) == (LandType_LAND_RIVER as i32))
            {
                self.IsToDelete = (true as u32);
            }
        }
        if ((self.KillTime) > (0_u64)) {
            let mut ft: FILETIME = <FILETIME>::default();
            (unsafe { GetSystemTimeAsFileTime_130((&mut ft as *mut FILETIME)) });
            let now: u64 = (ft.dwLowDateTime).wrapping_add(((ft.dwHighDateTime) << (32_u64)));
            if ((now) >= (self.KillTime)) {
                self.IsToDelete = (true as u32);
            }
        }
        if (self.IsToDelete != 0) {
            AnimClass::destroy(self as *mut AnimClass);
                            AnimClass::operator_delete(self as *mut AnimClass as *mut c_void);
            return;
        }
        if (self.IsBrandNew != 0) {
            self.IsBrandNew = (false as u32);
            return;
        }
        if (self.Delay != 0) {
            self.Delay.postfix_dec();
            if !(self.Delay != 0) {
                (unsafe { AnimClass::Start((self as *mut AnimClass)) });
            }
        } else {
            (unsafe { self.Mark(MarkType_MARK_CHANGE) });
            if (unsafe { StageClass::Graphic_Logic(&raw mut self.Stage) }) {
                let stage: i32 = (unsafe { StageClass::Fetch_Stage(&raw mut self.Stage) });
                if (((self.xObject) != (0 as i32))
                    && ((unsafe {
                        fixed::to_u32(
                            &raw const (*(unsafe {
                                CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class)
                            }))
                            .Damage,
                        )
                    }) > (0_u32)))
                    && ((stage)
                        < ((*(unsafe {
                            CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .Stages))
                {
                    (unsafe {
                        let mut _rvalue: *const fixed = &(*(unsafe {
                            CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .Damage;
                        fixed::operator_add_assign(&raw mut self.Accum, _rvalue)
                    });
                    if (unsafe { fixed::operator_ge_8(&raw const self.Accum, 1) }) {
                        let mut damage: i32 =
                            ((unsafe { fixed::to_u32(&raw const self.Accum) }) as i32);
                        (unsafe {
                            let mut _rvalue: fixed = std::mem::zeroed();
                            fixed::construct_1(&raw mut _rvalue, damage);
                            fixed::operator_sub_assign(&raw mut self.Accum, &mut _rvalue)
                        });
                        if (((unsafe {
                            ObjectClass::Take_Damage(
                                &raw mut (*(unsafe { As_Object_123(self.xObject, true) })),
                                &mut damage,
                                0,
                                WarheadType_WARHEAD_FIRE,
                                std::ptr::null_mut(),
                                false,
                            )
                        }) as i32)
                            == (ResultType_RESULT_DESTROYED as i32))
                        {
                            if (unsafe { Target_Legal_121(self.VirtualAnimTarget) }) {
                                AnimClass::destroy((unsafe { As_Animation_122(self.VirtualAnimTarget, true) }));
                                AnimClass::operator_delete((unsafe { As_Animation_122(self.VirtualAnimTarget, true) }) as *mut c_void);
                            }
                            AnimClass::destroy(self as *mut AnimClass);
                            AnimClass::operator_delete(self as *mut AnimClass as *mut c_void);
                            return;
                        }
                    }
                }
                if ((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class) }))
                    .Biggest
                    != 0)
                    && ((((*(unsafe {
                        CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class)
                    }))
                    .Start)
                        + (stage))
                        == ((*(unsafe {
                            CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .Biggest))
                {
                    (unsafe { AnimClass::Middle((self as *mut AnimClass)) });
                }
                if (((self.Loops as i32) <= (1))
                    && ((stage)
                        >= ((*(unsafe {
                            CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .Stages)))
                    || (((self.Loops as i32) > (1))
                        && ((stage)
                            >= (((*(unsafe {
                                CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class)
                            }))
                            .LoopEnd)
                                - ((*(unsafe {
                                    CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class)
                                }))
                                .Start))))
                {
                    if ((self.Loops as i32) > (0)) {
                        self.Loops.postfix_dec();
                    }
                    if ((self.Loops as i32) != (0)) {
                        (unsafe {
                            let _stage: i32 = (*(unsafe {
                                CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class)
                            }))
                            .LoopStart;
                            StageClass::Set_Stage(&raw mut self.Stage, _stage)
                        });
                    } else {
                        if (((*(unsafe {
                            CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .VirtualAnim as i32)
                            != (AnimType_ANIM_NONE as i32))
                        {
                            (unsafe { AnimClass::Make_Invisible((self as *mut AnimClass)) });
                            if !(unsafe { Target_Legal_121(self.VirtualAnimTarget) }) {
                                if (((*(unsafe {
                                    CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class)
                                }))
                                .ChainTo as i32)
                                    != (AnimType_ANIM_NONE as i32))
                                {
                                    (unsafe { AnimClass::Chain((self as *mut AnimClass)) });
                                } else {
                                    AnimClass::destroy(self as *mut AnimClass);
                            AnimClass::operator_delete(self as *mut AnimClass as *mut c_void);
                                }
                            }
                        } else {
                            if (((*(unsafe {
                                CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class)
                            }))
                            .VirtualStages)
                                < (0))
                                || ((stage)
                                    >= ((*(unsafe {
                                        CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class)
                                    }))
                                    .VirtualStages))
                            {
                                if (((*(unsafe {
                                    CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class)
                                }))
                                .ChainTo as i32)
                                    != (AnimType_ANIM_NONE as i32))
                                {
                                    (unsafe { AnimClass::Chain((self as *mut AnimClass)) });
                                } else {
                                    AnimClass::destroy(self as *mut AnimClass);
                            AnimClass::operator_delete(self as *mut AnimClass as *mut c_void);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
pub unsafe fn Attach_To(this: *mut Self, mut obj: *mut ObjectClass) {
        ();
        ();
        if (obj).is_null() {
            return;
        }
        ();
        if (((unsafe { ObjectClass::In_Which_Layer(&raw const (*(obj).cast_const())) }) as i32)
            == (LayerType_LAYER_GROUND as i32))
        {
            (unsafe { ObjectClass::Mark(&raw mut (*obj), MarkType_MARK_OVERLAP_UP) });
        }
        (*obj).IsAnimAttached = (true as u32);
        if (((unsafe { ObjectClass::In_Which_Layer(&raw const (*(obj).cast_const())) }) as i32)
            == (LayerType_LAYER_GROUND as i32))
        {
            (unsafe { ObjectClass::Mark(&raw mut (*obj), MarkType_MARK_OVERLAP_DOWN) });
        }
        (unsafe { ObjectClass::Limbo(this as *mut ObjectClass) });
        (*this).xObject = (unsafe { AbstractClass::As_Target(&raw const (*(obj as *mut AbstractClass))) });
        (unsafe {
            let _coord: u32 = (*this).Coord;
            ObjectClass::Unlimbo(this as *mut ObjectClass, _coord, (anon_16_DIR_N as u8))
        });
        (*this).AttachLayer = (unsafe { (*(this).cast_const()).In_Which_Layer() });
        (*this).Height = if (((*this).AttachLayer as i32) == (LayerType_LAYER_GROUND as i32)) {
            (anon_86_FLIGHT_LEVEL as i32)
        } else {
            0
        };
        (*this).Coord = (unsafe {
            Coord_Sub_35(
                (*this).Coord,
                (unsafe { ObjectClass::Target_Coord(&raw const (*(obj).cast_const())) }),
            )
        });
    }
pub unsafe fn Sort_Above(this: *mut Self, mut target: i32) {
        (*this).SortTarget = target;
    }
pub unsafe fn In_Which_Layer(&self) -> LayerType {
        ();
        ();
        if ((self.AttachLayer as i32) != (LayerType_LAYER_NONE as i32)) {
            return self.AttachLayer;
        }
        if (((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class) })).Type
            as i32)
            >= (AnimType_ANIM_CORPSE1 as i32))
            && (((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class) })).Type
                as i32)
                <= (AnimType_ANIM_CORPSE3 as i32))
        {
            return (LayerType_LAYER_SURFACE);
        }
        if (unsafe { Target_Legal_121(self.xObject) }) {
            return (unsafe {
                ObjectClass::In_Which_Layer(
                    &raw const (*(unsafe { As_Object_123(self.xObject, true) }).cast_const()),
                )
            });
        }
        if ((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class) }))
            .IsGroundLayer
            != 0)
        {
            return (LayerType_LAYER_GROUND);
        }
        return (LayerType_LAYER_AIR);
    }
pub unsafe fn Start(this: *mut Self) {
        ();
        ();
        (unsafe { (*this).Mark(MarkType_MARK_CHANGE) });
        (unsafe {
            let _sound: VocType =
                (*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) }))
                    .Sound;
            let _coord: u32 = (*this).Coord;
            Sound_Effect_133(_sound, _coord)
        });
        if !((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) })).Biggest
            != 0)
        {
            (unsafe { AnimClass::Middle(this) });
        }
    }
pub unsafe fn Middle(this: *mut Self) {
        ();
        ();
        let mut cell: i16 =
            (unsafe { Coord_Cell_49((unsafe { (*(this).cast_const()).Center_Coord() })) });
        let mut cellptr: *mut CellClass = (&mut (*(unsafe {
            MapClass::operator_index_4(
                &raw mut (*Map_84_get_mut()),
                cell,
            )
        })) as *mut CellClass);
        if (((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) })).Type
            as i32)
            == (AnimType_ANIM_ATOM_BLAST as i32))
        {
            (unsafe { AnimClass::Do_Atom_Damage((*this).OwnerHouse, cell) });
        }
        if ((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .IsScorcher
            != 0)
        {
            {
                let mut __p: *mut SmudgeClass = (SmudgeClass::operator_new(std::mem::size_of::<SmudgeClass>()) as *mut SmudgeClass);
                if !__p.is_null() { SmudgeClass::construct_2(
                    __p,
                    (unsafe {
                        Random_Pick_53(SmudgeType_SMUDGE_SCORCH1, SmudgeType_SMUDGE_SCORCH6)
                    }),
                    (unsafe { (*(this).cast_const()).Center_Coord() }),
                ); }
                __p
            };
        }
        if ((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .IsCraterForming
            != 0)
        {
            (unsafe { CellClass::Reduce_Tiberium(&raw mut (*cellptr), 6) });
            {
                let mut __p: *mut SmudgeClass = (SmudgeClass::operator_new(std::mem::size_of::<SmudgeClass>()) as *mut SmudgeClass);
                if !__p.is_null() { SmudgeClass::construct_2(
                    __p,
                    SmudgeType_SMUDGE_CRATER1,
                    (unsafe { (*(this).cast_const()).Center_Coord() }),
                ); }
                __p
            };
        }
        let mut newanim: *mut AnimClass = std::ptr::null_mut();
        'switch: {
            match {
                ((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) })).Type
                    as i32)
            } {
                __v if __v == (AnimType_ANIM_NAPALM1 as i32)
                    || __v == (AnimType_ANIM_NAPALM2 as i32)
                    || __v == (AnimType_ANIM_NAPALM3 as i32) =>
                {
                    {
                        let mut __p: *mut AnimClass = (AnimClass::operator_new_5(std::mem::size_of::<AnimClass>()) as *mut AnimClass);
                        if !__p.is_null() { AnimClass::construct_2(
                            __p,
                            AnimType_ANIM_FIRE_SMALL,
                            (unsafe {
                                MapClass::Closest_Free_Spot(
                                    &raw const (*Map_84_get_mut()),
                                    (unsafe {
                                        Coord_Scatter_62(
                                            (unsafe { (*(this).cast_const()).Center_Coord() }),
                                            64_u32,
                                            false,
                                        )
                                    }),
                                    true,
                                )
                            }),
                            0_u8,
                            ((unsafe { Random_Pick_52(1, 2) }) as c_char),
                        ); }
                        __p
                    };
                    if (unsafe { Percent_Chance_134(50) }) {
                        {
                            let mut __p: *mut AnimClass = (AnimClass::operator_new_5(std::mem::size_of::<AnimClass>()) as *mut AnimClass);
                            if !__p.is_null() { AnimClass::construct_2(
                                __p,
                                AnimType_ANIM_FIRE_SMALL,
                                (unsafe {
                                    MapClass::Closest_Free_Spot(
                                        &raw const (*Map_84_get_mut()),
                                        (unsafe {
                                            Coord_Scatter_62(
                                                (unsafe { (*(this).cast_const()).Center_Coord() }),
                                                160_u32,
                                                false,
                                            )
                                        }),
                                        true,
                                    )
                                }),
                                0_u8,
                                ((unsafe { Random_Pick_52(1, 2) }) as c_char),
                            ); }
                            __p
                        };
                    }
                    if (unsafe { Percent_Chance_134(50) }) {
                        {
                            let mut __p: *mut AnimClass = (AnimClass::operator_new_5(std::mem::size_of::<AnimClass>()) as *mut AnimClass);
                            if !__p.is_null() { AnimClass::construct_2(
                                __p,
                                AnimType_ANIM_FIRE_MED,
                                (unsafe {
                                    MapClass::Closest_Free_Spot(
                                        &raw const (*Map_84_get_mut()),
                                        (unsafe {
                                            Coord_Scatter_62(
                                                (unsafe { (*(this).cast_const()).Center_Coord() }),
                                                112_u32,
                                                false,
                                            )
                                        }),
                                        true,
                                    )
                                }),
                                0_u8,
                                ((unsafe { Random_Pick_52(1, 2) }) as c_char),
                            ); }
                            __p
                        };
                    }
                    break 'switch;
                }
                __v if __v == (AnimType_ANIM_FIRE_MED as i32)
                    || __v == (AnimType_ANIM_FIRE_MED2 as i32) =>
                {
                    newanim = {
                        let mut __p: *mut AnimClass = (AnimClass::operator_new_5(std::mem::size_of::<AnimClass>()) as *mut AnimClass);
                        if !__p.is_null() { AnimClass::construct_2(
                            __p,
                            AnimType_ANIM_FIRE_SMALL,
                            (unsafe { (*(this).cast_const()).Center_Coord() }),
                            0_u8,
                            ((unsafe { Random_Pick_52(1, 2) }) as c_char),
                        ); }
                        __p
                    };
                    if (!((newanim).is_null())) && (((*this).xObject) != (0 as i32)) {
                        (unsafe {
                            AnimClass::Attach_To(
                                &raw mut (*newanim),
                                (unsafe { As_Object_123((*this).xObject, true) }),
                            )
                        });
                    }
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
    }
pub unsafe fn Chain(this: *mut Self) {
        if (((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) })).ChainTo
            as i32)
            != (AnimType_ANIM_NONE as i32))
        {
            (unsafe {
                let _ptr: *mut AnimTypeClass = ((unsafe {
                    AnimTypeClass::As_Reference(
                        (*(unsafe {
                            CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class)
                        }))
                        .ChainTo,
                    )
                }) as *mut AnimTypeClass);
                CCPtr_AnimTypeClass_::operator_assign_10(&raw mut (*this).Class, _ptr)
            });
            if (((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .Stages)
                == (-1_i32))
            {
                (*IsTheaterShape_112_get_mut()) = ((*(unsafe {
                    CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class)
                }))
                .IsTheater
                    != 0);
                ((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) }))
                    .Stages) = (unsafe {
                    Get_Build_Frame_Count_120(
                        (unsafe {
                            AnimTypeClass::Get_Image_Data(
                                &raw const (*(unsafe {
                                    CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class)
                                })
                                .cast_const()),
                            )
                        }),
                    )
                });
                (*IsTheaterShape_112_get_mut()) = false;
            }
            if (((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .LoopEnd)
                == (-1_i32))
            {
                ((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) }))
                    .LoopEnd) =
                    (*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) }))
                        .Stages;
            }
            (*this).IsToDelete = (false as u32);
            (*this).Loops =
                ((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) }))
                    .Loops as c_char);
            (*this).Accum = {
                let mut __v: fixed = std::mem::zeroed();
                fixed::construct_1(&raw mut __v, 0);
                __v
            };
            if ((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .IsNormalized
                != 0)
            {
                (unsafe {
                    let _rate: i32 = (unsafe {
                        OptionsClass::Normalize_Delay(
                            &raw const (*Options_117_get_mut()),
                            (*(unsafe {
                                CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class)
                            }))
                            .Delay,
                        )
                    });
                    StageClass::Set_Rate(&raw mut (*this).Stage, _rate)
                });
            } else {
                (unsafe {
                    let _rate: i32 = (*(unsafe {
                        CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class)
                    }))
                    .Delay;
                    StageClass::Set_Rate(&raw mut (*this).Stage, _rate)
                });
            }
            (unsafe {
                let _stage: i32 =
                    (*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) }))
                        .Start;
                StageClass::Set_Stage(&raw mut (*this).Stage, _stage)
            });
            (unsafe { AnimClass::Start(this) });
        }
    }
pub unsafe fn Detach(&mut self, target: i32, all: bool) {
        ();
        ();
        if all {
            if (unsafe { Target_Legal_121(self.VirtualAnimTarget) })
                && ((self.VirtualAnimTarget) == (target))
            {
                self.VirtualAnimTarget = (0 as i32);
                if (self.IsInvisible != 0) {
                    self.IsToDelete = (true as u32);
                    (unsafe { self.Mark(MarkType_MARK_UP) });
                }
            }
            if ((self.xObject) == (target)) {
                (unsafe {
                    let _object: *const ObjectClass = (self as *mut AnimClass) as *const ObjectClass;
                    let _layer: LayerType = (unsafe { self.In_Which_Layer() });
                    DisplayClass::Remove(&raw mut (*(Map_84_get_mut() as *mut MapClass as *mut DisplayClass)),
                        _object,
                        _layer,
                    )
                });
                self.xObject = (0 as i32);
                self.AttachLayer = LayerType_LAYER_NONE;
                self.IsToDelete = (true as u32);
                (unsafe { self.Mark(MarkType_MARK_UP) });
            }
        }
    }
pub unsafe fn Do_Atom_Damage(mut ownerhouse: HousesType, mut cell: i16) {
        let mut building: *mut BuildingClass = std::ptr::null_mut();
        let mut backup: *mut TechnoClass = std::ptr::null_mut();
        if ((ownerhouse as i32) != (HousesType_HOUSE_NONE as i32)) {
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        LogicStub::Count(
                            &raw const (*Logic_85_get_mut()),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut ObjectClass = (unsafe {
                            LogicStub::operator_index(
                                &raw const (*Logic_85_get_mut()),
                                index,
                            )
                        });
                        if ((!((obj).is_null()))
                            && (unsafe {
                                ObjectClass::Is_Techno(&raw const (*(obj).cast_const()))
                            }))
                            && (((unsafe { AbstractClass::Owner(&raw const (*(obj as *mut AbstractClass))) }) as i32)
                                == (ownerhouse as i32))
                        {
                            backup = (obj as *mut TechnoClass);
                            if (((unsafe { AbstractClass::What_Am_I(&raw const (*(obj as *mut AbstractClass))) }) as i32)
                                == (RTTIType_RTTI_BUILDING as i32))
                                && (unsafe {
                                    BuildingClass::operator_eq(
                                        &raw const (*(obj as *mut BuildingClass)),
                                        (BuildingType_STRUCT_MSLO as i32),
                                    )
                                })
                            {
                                building = (obj as *mut BuildingClass);
                                break 'loop_;
                            }
                        }
                    }
                    index.postfix_inc();
                }
            }
            if (building).is_null() {
                building = (backup as *mut BuildingClass);
            }
        }
        let mut radius: i32 = 0_i32;
        let mut rawdamage: i32 = 0_i32;
        if (((*Session_75_get_mut()).Type as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {
            radius = 4;
            rawdamage = (*Rule_74_get_mut()).AtomDamage;
        } else {
            radius = 3;
            rawdamage =
                (((*Rule_74_get_mut()).AtomDamage) / (5));
        }
        (unsafe {
            Wide_Area_Damage_135(
                (unsafe { Cell_Coord_30(cell) }),
                ((radius) * (256)),
                rawdamage,
                (building as *mut TechnoClass),
                WarheadType_WARHEAD_FIRE,
            )
        });
        (unsafe { Shake_The_Screen_136(3) });
        if (((*Session_75_get_mut()).Type as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {}
    }
pub unsafe fn Set_Owner(&mut self, owner: HousesType) {
        self.OwnerHouse = owner;
        if (unsafe { Target_Legal_121(self.VirtualAnimTarget) }) {
            (unsafe {
                (*(unsafe { As_Animation_122(self.VirtualAnimTarget, true) })).Set_Owner(owner)
            });
        }
    }
pub unsafe fn Set_Visible_Flags(this: *mut Self, mut flags: u32) {
        (*this).VisibleFlags = flags;
        if (unsafe { Target_Legal_121((*this).VirtualAnimTarget) }) {
            (unsafe {
                AnimClass::Set_Visible_Flags(
                    &raw mut (*(unsafe { As_Animation_122((*this).VirtualAnimTarget, true) })),
                    flags,
                )
            });
        }
    }
unsafe fn Owner(&self) -> HousesType {
        return self.OwnerHouse;
    }
unsafe fn Can_Place_Here(&self, _a0: u32) -> bool {
        return true;
    }
unsafe fn Class_Of(&self) -> *const ObjectTypeClass {
        return &(*(unsafe { CCPtr_AnimTypeClass_::operator_deref(&raw const self.Class) } as *const AnimTypeClass as *const ObjectTypeClass));
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _simple_124_SyncCell<T>(T);
impl<T> std::ops::Deref for _simple_124_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _simple_124_SyncCell<T> {}
unsafe impl<T> Send for _simple_124_SyncCell<T> {}

unsafe fn __static_init__simple_124() -> _simple_124_SyncCell<[i16; 1]> {
    _simple_124_SyncCell(unsafe {  [32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _simple_124: std::sync::OnceLock<_simple_124_SyncCell<[i16; 1]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _simple_124_get() -> &'static [i16; 1] {
    &_simple_124.get_or_init(|| unsafe { __static_init__simple_124() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _simple_124_get_mut() -> &'static mut [i16; 1] {
    let cell = _simple_124.get_or_init(|| unsafe { __static_init__simple_124() });
    &mut (*(cell as *const _simple_124_SyncCell<[i16; 1]> as *mut _simple_124_SyncCell<[i16; 1]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OverlapAtom_125_SyncCell<T>(T);
impl<T> std::ops::Deref for OverlapAtom_125_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OverlapAtom_125_SyncCell<T> {}
unsafe impl<T> Send for OverlapAtom_125_SyncCell<T> {}

unsafe fn __static_init_OverlapAtom_125() -> OverlapAtom_125_SyncCell<[i16; 16]> {
    OverlapAtom_125_SyncCell(unsafe { 
    [
        ((((-128_i32) * (2)) - (1)) as i16),
        (((-128_i32) * (2)) as i16),
        ((((-128_i32) * (2)) + (1)) as i16),
        ((((-128_i32) * (1)) - (1)) as i16),
        (((-128_i32) * (1)) as i16),
        ((((-128_i32) * (1)) + (1)) as i16),
        ((((-128_i32) * (0)) - (1)) as i16),
        (((-128_i32) * (0)) as i16),
        ((((-128_i32) * (0)) + (1)) as i16),
        ((((128) * (1)) - (1)) as i16),
        (((128) * (1)) as i16),
        ((((128) * (1)) + (1)) as i16),
        ((((128) * (2)) - (1)) as i16),
        (((128) * (2)) as i16),
        ((((128) * (2)) + (1)) as i16),
        32767_i16,
    ]

    })
}

/// The static, initialised exactly once.
pub static OverlapAtom_125: std::sync::OnceLock<OverlapAtom_125_SyncCell<[i16; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OverlapAtom_125_get() -> &'static [i16; 16] {
    &OverlapAtom_125.get_or_init(|| unsafe { __static_init_OverlapAtom_125() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OverlapAtom_125_get_mut() -> &'static mut [i16; 16] {
    let cell = OverlapAtom_125.get_or_init(|| unsafe { __static_init_OverlapAtom_125() });
    &mut (*(cell as *const OverlapAtom_125_SyncCell<[i16; 16]> as *mut OverlapAtom_125_SyncCell<[i16; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OverlapFlag_126_SyncCell<T>(T);
impl<T> std::ops::Deref for OverlapFlag_126_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OverlapFlag_126_SyncCell<T> {}
unsafe impl<T> Send for OverlapFlag_126_SyncCell<T> {}

unsafe fn __static_init_OverlapFlag_126() -> OverlapFlag_126_SyncCell<[i16; 7]> {
    OverlapFlag_126_SyncCell(unsafe { 
    [
        0_i16,
        1_i16,
        (-128_i32 as i16),
        (-((128) - (1)) as i16),
        128_i16,
        (((128) + (1)) as i16),
        32767_i16,
    ]

    })
}

/// The static, initialised exactly once.
pub static OverlapFlag_126: std::sync::OnceLock<OverlapFlag_126_SyncCell<[i16; 7]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OverlapFlag_126_get() -> &'static [i16; 7] {
    &OverlapFlag_126.get_or_init(|| unsafe { __static_init_OverlapFlag_126() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OverlapFlag_126_get_mut() -> &'static mut [i16; 7] {
    let cell = OverlapFlag_126.get_or_init(|| unsafe { __static_init_OverlapFlag_126() });
    &mut (*(cell as *const OverlapFlag_126_SyncCell<[i16; 7]> as *mut OverlapFlag_126_SyncCell<[i16; 7]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _list_127_SyncCell<T>(T);
impl<T> std::ops::Deref for _list_127_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _list_127_SyncCell<T> {}
unsafe impl<T> Send for _list_127_SyncCell<T> {}

unsafe fn __static_init__list_127() -> _list_127_SyncCell<[i16; 1]> {
    _list_127_SyncCell(unsafe {  [32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _list_127: std::sync::OnceLock<_list_127_SyncCell<[i16; 1]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _list_127_get() -> &'static [i16; 1] {
    &_list_127.get_or_init(|| unsafe { __static_init__list_127() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _list_127_get_mut() -> &'static mut [i16; 1] {
    let cell = _list_127.get_or_init(|| unsafe { __static_init__list_127() });
    &mut (*(cell as *const _list_127_SyncCell<[i16; 1]> as *mut _list_127_SyncCell<[i16; 1]>)).0
}
pub unsafe fn Anim_From_Name_131(mut name: *const c_char) -> AnimType {
    if (name).is_null() {
        return (AnimType_ANIM_NONE);
    }
    {
        let mut anim: i32 = (AnimType_ANIM_FIRST as i32);
        'loop_: while ((anim) < (AnimType_ANIM_COUNT as i32)) {
            'for_body: {
                if ((unsafe {
                    stricmp_19(
                        (*(unsafe { AnimTypeClass::As_Reference(((anim) as AnimType)) })).IniName,
                        name,
                    )
                }) == (0))
                {
                    return ((anim) as AnimType);
                }
            }
            anim.postfix_inc();
        }
    }
    return (AnimType_ANIM_NONE);
}
pub unsafe fn Shorten_Attached_Anims_87(mut obj: *mut ObjectClass) {
    if !((obj).is_null()) {
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    AnimPoolClass::Count(
                        &raw const (*Anims_106_get_mut()),
                    )
                }))
            {
                'for_body: {
                    let mut anim: *mut AnimClass = &mut (*(unsafe {
                        AnimPoolClass::Ptr(
                            &raw const (*Anims_106_get_mut()),
                            index,
                        )
                    }));
                    if ((unsafe { As_Object_123((*anim).xObject, true) }) == (obj)) {
                        (*anim).Loops = (0 as c_char);
                    }
                }
                index.postfix_inc();
            }
        }
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Frame_71_SyncCell<T>(T);
impl<T> std::ops::Deref for Frame_71_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Frame_71_SyncCell<T> {}
unsafe impl<T> Send for Frame_71_SyncCell<T> {}

unsafe fn __static_init_Frame_71() -> Frame_71_SyncCell<i32> {
    Frame_71_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Frame_71: std::sync::OnceLock<Frame_71_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Frame_71_get() -> &'static i32 {
    &Frame_71.get_or_init(|| unsafe { __static_init_Frame_71() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Frame_71_get_mut() -> &'static mut i32 {
    let cell = Frame_71.get_or_init(|| unsafe { __static_init_Frame_71() });
    &mut (*(cell as *const Frame_71_SyncCell<i32> as *mut Frame_71_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameActive_72_SyncCell<T>(T);
impl<T> std::ops::Deref for GameActive_72_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameActive_72_SyncCell<T> {}
unsafe impl<T> Send for GameActive_72_SyncCell<T> {}

unsafe fn __static_init_GameActive_72() -> GameActive_72_SyncCell<bool> {
    GameActive_72_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static GameActive_72: std::sync::OnceLock<GameActive_72_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameActive_72_get() -> &'static bool {
    &GameActive_72.get_or_init(|| unsafe { __static_init_GameActive_72() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameActive_72_get_mut() -> &'static mut bool {
    let cell = GameActive_72.get_or_init(|| unsafe { __static_init_GameActive_72() });
    &mut (*(cell as *const GameActive_72_SyncCell<bool> as *mut GameActive_72_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioInit_73_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioInit_73_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioInit_73_SyncCell<T> {}
unsafe impl<T> Send for ScenarioInit_73_SyncCell<T> {}

unsafe fn __static_init_ScenarioInit_73() -> ScenarioInit_73_SyncCell<i32> {
    ScenarioInit_73_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static ScenarioInit_73: std::sync::OnceLock<ScenarioInit_73_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_73_get() -> &'static i32 {
    &ScenarioInit_73.get_or_init(|| unsafe { __static_init_ScenarioInit_73() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_73_get_mut() -> &'static mut i32 {
    let cell = ScenarioInit_73.get_or_init(|| unsafe { __static_init_ScenarioInit_73() });
    &mut (*(cell as *const ScenarioInit_73_SyncCell<i32> as *mut ScenarioInit_73_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RandomPickCalls_51_SyncCell<T>(T);
impl<T> std::ops::Deref for RandomPickCalls_51_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RandomPickCalls_51_SyncCell<T> {}
unsafe impl<T> Send for RandomPickCalls_51_SyncCell<T> {}

unsafe fn __static_init_RandomPickCalls_51() -> RandomPickCalls_51_SyncCell<i32> {
    RandomPickCalls_51_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static RandomPickCalls_51: std::sync::OnceLock<RandomPickCalls_51_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RandomPickCalls_51_get() -> &'static i32 {
    &RandomPickCalls_51.get_or_init(|| unsafe { __static_init_RandomPickCalls_51() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RandomPickCalls_51_get_mut() -> &'static mut i32 {
    let cell = RandomPickCalls_51.get_or_init(|| unsafe { __static_init_RandomPickCalls_51() });
    &mut (*(cell as *const RandomPickCalls_51_SyncCell<i32> as *mut RandomPickCalls_51_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Rule_74_SyncCell<T>(T);
impl<T> std::ops::Deref for Rule_74_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Rule_74_SyncCell<T> {}
unsafe impl<T> Send for Rule_74_SyncCell<T> {}

unsafe fn __static_init_Rule_74() -> Rule_74_SyncCell<RulesStub> {
    Rule_74_SyncCell(unsafe { 
    {
        let mut __v: RulesStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Rule_74: std::sync::OnceLock<Rule_74_SyncCell<RulesStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Rule_74_get() -> &'static RulesStub {
    &Rule_74.get_or_init(|| unsafe { __static_init_Rule_74() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Rule_74_get_mut() -> &'static mut RulesStub {
    let cell = Rule_74.get_or_init(|| unsafe { __static_init_Rule_74() });
    &mut (*(cell as *const Rule_74_SyncCell<RulesStub> as *mut Rule_74_SyncCell<RulesStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Session_75_SyncCell<T>(T);
impl<T> std::ops::Deref for Session_75_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Session_75_SyncCell<T> {}
unsafe impl<T> Send for Session_75_SyncCell<T> {}

unsafe fn __static_init_Session_75() -> Session_75_SyncCell<SessionStub> {
    Session_75_SyncCell(unsafe { 
    {
        let mut __v: SessionStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Session_75: std::sync::OnceLock<Session_75_SyncCell<SessionStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Session_75_get() -> &'static SessionStub {
    &Session_75.get_or_init(|| unsafe { __static_init_Session_75() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Session_75_get_mut() -> &'static mut SessionStub {
    let cell = Session_75.get_or_init(|| unsafe { __static_init_Session_75() });
    &mut (*(cell as *const Session_75_SyncCell<SessionStub> as *mut Session_75_SyncCell<SessionStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerPtr_76_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerPtr_76_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerPtr_76_SyncCell<T> {}
unsafe impl<T> Send for PlayerPtr_76_SyncCell<T> {}

unsafe fn __static_init_PlayerPtr_76() -> PlayerPtr_76_SyncCell<*mut HouseClass> {
    PlayerPtr_76_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static PlayerPtr_76: std::sync::OnceLock<PlayerPtr_76_SyncCell<*mut HouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_76_get() -> &'static *mut HouseClass {
    &PlayerPtr_76.get_or_init(|| unsafe { __static_init_PlayerPtr_76() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_76_get_mut() -> &'static mut *mut HouseClass {
    let cell = PlayerPtr_76.get_or_init(|| unsafe { __static_init_PlayerPtr_76() });
    &mut (*(cell as *const PlayerPtr_76_SyncCell<*mut HouseClass> as *mut PlayerPtr_76_SyncCell<*mut HouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Map_84_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_84_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_84_SyncCell<T> {}
unsafe impl<T> Send for Map_84_SyncCell<T> {}

unsafe fn __static_init_Map_84() -> Map_84_SyncCell<MapClass> {
    Map_84_SyncCell(unsafe { 
    {
        let mut __v: MapClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Map_84: std::sync::OnceLock<Map_84_SyncCell<MapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_84_get() -> &'static MapClass {
    &Map_84.get_or_init(|| unsafe { __static_init_Map_84() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_84_get_mut() -> &'static mut MapClass {
    let cell = Map_84.get_or_init(|| unsafe { __static_init_Map_84() });
    &mut (*(cell as *const Map_84_SyncCell<MapClass> as *mut Map_84_SyncCell<MapClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Logic_85_SyncCell<T>(T);
impl<T> std::ops::Deref for Logic_85_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Logic_85_SyncCell<T> {}
unsafe impl<T> Send for Logic_85_SyncCell<T> {}

unsafe fn __static_init_Logic_85() -> Logic_85_SyncCell<LogicStub> {
    Logic_85_SyncCell(unsafe { 
    {
        let mut __v: LogicStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Logic_85: std::sync::OnceLock<Logic_85_SyncCell<LogicStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Logic_85_get() -> &'static LogicStub {
    &Logic_85.get_or_init(|| unsafe { __static_init_Logic_85() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Logic_85_get_mut() -> &'static mut LogicStub {
    let cell = Logic_85.get_or_init(|| unsafe { __static_init_Logic_85() });
    &mut (*(cell as *const Logic_85_SyncCell<LogicStub> as *mut Logic_85_SyncCell<LogicStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubMapCells_79_SyncCell<T>(T);
impl<T> std::ops::Deref for StubMapCells_79_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubMapCells_79_SyncCell<T> {}
unsafe impl<T> Send for StubMapCells_79_SyncCell<T> {}

unsafe fn __static_init_StubMapCells_79() -> StubMapCells_79_SyncCell<Box<[CellClass]>> {
    StubMapCells_79_SyncCell(vec![CellClass::default(); 16384].into_boxed_slice())
}

/// The static, initialised exactly once.
pub static StubMapCells_79: std::sync::OnceLock<StubMapCells_79_SyncCell<Box<[CellClass]>>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubMapCells_79_get() -> &'static [CellClass] {
    &StubMapCells_79.get_or_init(|| unsafe { __static_init_StubMapCells_79() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubMapCells_79_get_mut() -> &'static mut [CellClass] {
    let cell = StubMapCells_79.get_or_init(|| unsafe { __static_init_StubMapCells_79() });
    &mut (*(cell as *const StubMapCells_79_SyncCell<Box<[CellClass]>> as *mut StubMapCells_79_SyncCell<Box<[CellClass]>>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FadingShade_80_SyncCell<T>(T);
impl<T> std::ops::Deref for FadingShade_80_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FadingShade_80_SyncCell<T> {}
unsafe impl<T> Send for FadingShade_80_SyncCell<T> {}

unsafe fn __static_init_FadingShade_80() -> FadingShade_80_SyncCell<[u8; 256]> {
    FadingShade_80_SyncCell(unsafe {  [0_u8; 256] 
    })
}

/// The static, initialised exactly once.
pub static FadingShade_80: std::sync::OnceLock<FadingShade_80_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FadingShade_80_get() -> &'static [u8; 256] {
    &FadingShade_80.get_or_init(|| unsafe { __static_init_FadingShade_80() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FadingShade_80_get_mut() -> &'static mut [u8; 256] {
    let cell = FadingShade_80.get_or_init(|| unsafe { __static_init_FadingShade_80() });
    &mut (*(cell as *const FadingShade_80_SyncCell<[u8; 256]> as *mut FadingShade_80_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitShadow_81_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitShadow_81_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitShadow_81_SyncCell<T> {}
unsafe impl<T> Send for UnitShadow_81_SyncCell<T> {}

unsafe fn __static_init_UnitShadow_81() -> UnitShadow_81_SyncCell<[u8; 256]> {
    UnitShadow_81_SyncCell(unsafe {  [0_u8; 256] 
    })
}

/// The static, initialised exactly once.
pub static UnitShadow_81: std::sync::OnceLock<UnitShadow_81_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitShadow_81_get() -> &'static [u8; 256] {
    &UnitShadow_81.get_or_init(|| unsafe { __static_init_UnitShadow_81() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitShadow_81_get_mut() -> &'static mut [u8; 256] {
    let cell = UnitShadow_81.get_or_init(|| unsafe { __static_init_UnitShadow_81() });
    &mut (*(cell as *const UnitShadow_81_SyncCell<[u8; 256]> as *mut UnitShadow_81_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TranslucentTable_82_SyncCell<T>(T);
impl<T> std::ops::Deref for TranslucentTable_82_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TranslucentTable_82_SyncCell<T> {}
unsafe impl<T> Send for TranslucentTable_82_SyncCell<T> {}

unsafe fn __static_init_TranslucentTable_82() -> TranslucentTable_82_SyncCell<[u8; 256]> {
    TranslucentTable_82_SyncCell(unsafe {  [0_u8; 256] 
    })
}

/// The static, initialised exactly once.
pub static TranslucentTable_82: std::sync::OnceLock<TranslucentTable_82_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TranslucentTable_82_get() -> &'static [u8; 256] {
    &TranslucentTable_82.get_or_init(|| unsafe { __static_init_TranslucentTable_82() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TranslucentTable_82_get_mut() -> &'static mut [u8; 256] {
    let cell = TranslucentTable_82.get_or_init(|| unsafe { __static_init_TranslucentTable_82() });
    &mut (*(cell as *const TranslucentTable_82_SyncCell<[u8; 256]> as *mut TranslucentTable_82_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WhiteTranslucentTable_83_SyncCell<T>(T);
impl<T> std::ops::Deref for WhiteTranslucentTable_83_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WhiteTranslucentTable_83_SyncCell<T> {}
unsafe impl<T> Send for WhiteTranslucentTable_83_SyncCell<T> {}

unsafe fn __static_init_WhiteTranslucentTable_83() -> WhiteTranslucentTable_83_SyncCell<[u8; 256]> {
    WhiteTranslucentTable_83_SyncCell(unsafe {  [0_u8; 256] 
    })
}

/// The static, initialised exactly once.
pub static WhiteTranslucentTable_83: std::sync::OnceLock<WhiteTranslucentTable_83_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WhiteTranslucentTable_83_get() -> &'static [u8; 256] {
    &WhiteTranslucentTable_83.get_or_init(|| unsafe { __static_init_WhiteTranslucentTable_83() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WhiteTranslucentTable_83_get_mut() -> &'static mut [u8; 256] {
    let cell = WhiteTranslucentTable_83.get_or_init(|| unsafe { __static_init_WhiteTranslucentTable_83() });
    &mut (*(cell as *const WhiteTranslucentTable_83_SyncCell<[u8; 256]> as *mut WhiteTranslucentTable_83_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BodyShape_88_SyncCell<T>(T);
impl<T> std::ops::Deref for BodyShape_88_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BodyShape_88_SyncCell<T> {}
unsafe impl<T> Send for BodyShape_88_SyncCell<T> {}

unsafe fn __static_init_BodyShape_88() -> BodyShape_88_SyncCell<[i16; 32]> {
    BodyShape_88_SyncCell(unsafe {  [0_i16; 32] 
    })
}

/// The static, initialised exactly once.
pub static BodyShape_88: std::sync::OnceLock<BodyShape_88_SyncCell<[i16; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BodyShape_88_get() -> &'static [i16; 32] {
    &BodyShape_88.get_or_init(|| unsafe { __static_init_BodyShape_88() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BodyShape_88_get_mut() -> &'static mut [i16; 32] {
    let cell = BodyShape_88.get_or_init(|| unsafe { __static_init_BodyShape_88() });
    &mut (*(cell as *const BodyShape_88_SyncCell<[i16; 32]> as *mut BodyShape_88_SyncCell<[i16; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawShapeCalls_90_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawShapeCalls_90_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawShapeCalls_90_SyncCell<T> {}
unsafe impl<T> Send for DrawShapeCalls_90_SyncCell<T> {}

unsafe fn __static_init_DrawShapeCalls_90() -> DrawShapeCalls_90_SyncCell<i32> {
    DrawShapeCalls_90_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static DrawShapeCalls_90: std::sync::OnceLock<DrawShapeCalls_90_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeCalls_90_get() -> &'static i32 {
    &DrawShapeCalls_90.get_or_init(|| unsafe { __static_init_DrawShapeCalls_90() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeCalls_90_get_mut() -> &'static mut i32 {
    let cell = DrawShapeCalls_90.get_or_init(|| unsafe { __static_init_DrawShapeCalls_90() });
    &mut (*(cell as *const DrawShapeCalls_90_SyncCell<i32> as *mut DrawShapeCalls_90_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawShapeLastX_91_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawShapeLastX_91_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawShapeLastX_91_SyncCell<T> {}
unsafe impl<T> Send for DrawShapeLastX_91_SyncCell<T> {}

unsafe fn __static_init_DrawShapeLastX_91() -> DrawShapeLastX_91_SyncCell<i32> {
    DrawShapeLastX_91_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static DrawShapeLastX_91: std::sync::OnceLock<DrawShapeLastX_91_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastX_91_get() -> &'static i32 {
    &DrawShapeLastX_91.get_or_init(|| unsafe { __static_init_DrawShapeLastX_91() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastX_91_get_mut() -> &'static mut i32 {
    let cell = DrawShapeLastX_91.get_or_init(|| unsafe { __static_init_DrawShapeLastX_91() });
    &mut (*(cell as *const DrawShapeLastX_91_SyncCell<i32> as *mut DrawShapeLastX_91_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawShapeLastY_92_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawShapeLastY_92_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawShapeLastY_92_SyncCell<T> {}
unsafe impl<T> Send for DrawShapeLastY_92_SyncCell<T> {}

unsafe fn __static_init_DrawShapeLastY_92() -> DrawShapeLastY_92_SyncCell<i32> {
    DrawShapeLastY_92_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static DrawShapeLastY_92: std::sync::OnceLock<DrawShapeLastY_92_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastY_92_get() -> &'static i32 {
    &DrawShapeLastY_92.get_or_init(|| unsafe { __static_init_DrawShapeLastY_92() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastY_92_get_mut() -> &'static mut i32 {
    let cell = DrawShapeLastY_92.get_or_init(|| unsafe { __static_init_DrawShapeLastY_92() });
    &mut (*(cell as *const DrawShapeLastY_92_SyncCell<i32> as *mut DrawShapeLastY_92_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawShapeLastNum_93_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawShapeLastNum_93_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawShapeLastNum_93_SyncCell<T> {}
unsafe impl<T> Send for DrawShapeLastNum_93_SyncCell<T> {}

unsafe fn __static_init_DrawShapeLastNum_93() -> DrawShapeLastNum_93_SyncCell<i32> {
    DrawShapeLastNum_93_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static DrawShapeLastNum_93: std::sync::OnceLock<DrawShapeLastNum_93_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastNum_93_get() -> &'static i32 {
    &DrawShapeLastNum_93.get_or_init(|| unsafe { __static_init_DrawShapeLastNum_93() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastNum_93_get_mut() -> &'static mut i32 {
    let cell = DrawShapeLastNum_93.get_or_init(|| unsafe { __static_init_DrawShapeLastNum_93() });
    &mut (*(cell as *const DrawShapeLastNum_93_SyncCell<i32> as *mut DrawShapeLastNum_93_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawShapeLastWindow_94_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawShapeLastWindow_94_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawShapeLastWindow_94_SyncCell<T> {}
unsafe impl<T> Send for DrawShapeLastWindow_94_SyncCell<T> {}

unsafe fn __static_init_DrawShapeLastWindow_94() -> DrawShapeLastWindow_94_SyncCell<i32> {
    DrawShapeLastWindow_94_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static DrawShapeLastWindow_94: std::sync::OnceLock<DrawShapeLastWindow_94_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastWindow_94_get() -> &'static i32 {
    &DrawShapeLastWindow_94.get_or_init(|| unsafe { __static_init_DrawShapeLastWindow_94() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastWindow_94_get_mut() -> &'static mut i32 {
    let cell = DrawShapeLastWindow_94.get_or_init(|| unsafe { __static_init_DrawShapeLastWindow_94() });
    &mut (*(cell as *const DrawShapeLastWindow_94_SyncCell<i32> as *mut DrawShapeLastWindow_94_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawShapeLastFlags_95_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawShapeLastFlags_95_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawShapeLastFlags_95_SyncCell<T> {}
unsafe impl<T> Send for DrawShapeLastFlags_95_SyncCell<T> {}

unsafe fn __static_init_DrawShapeLastFlags_95() -> DrawShapeLastFlags_95_SyncCell<i32> {
    DrawShapeLastFlags_95_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static DrawShapeLastFlags_95: std::sync::OnceLock<DrawShapeLastFlags_95_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastFlags_95_get() -> &'static i32 {
    &DrawShapeLastFlags_95.get_or_init(|| unsafe { __static_init_DrawShapeLastFlags_95() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastFlags_95_get_mut() -> &'static mut i32 {
    let cell = DrawShapeLastFlags_95.get_or_init(|| unsafe { __static_init_DrawShapeLastFlags_95() });
    &mut (*(cell as *const DrawShapeLastFlags_95_SyncCell<i32> as *mut DrawShapeLastFlags_95_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawShapeLastShape_96_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawShapeLastShape_96_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawShapeLastShape_96_SyncCell<T> {}
unsafe impl<T> Send for DrawShapeLastShape_96_SyncCell<T> {}

unsafe fn __static_init_DrawShapeLastShape_96() -> DrawShapeLastShape_96_SyncCell<*const c_void> {
    DrawShapeLastShape_96_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static DrawShapeLastShape_96: std::sync::OnceLock<DrawShapeLastShape_96_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastShape_96_get() -> &'static *const c_void {
    &DrawShapeLastShape_96.get_or_init(|| unsafe { __static_init_DrawShapeLastShape_96() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastShape_96_get_mut() -> &'static mut *const c_void {
    let cell = DrawShapeLastShape_96.get_or_init(|| unsafe { __static_init_DrawShapeLastShape_96() });
    &mut (*(cell as *const DrawShapeLastShape_96_SyncCell<*const c_void> as *mut DrawShapeLastShape_96_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawShapeLastFading_97_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawShapeLastFading_97_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawShapeLastFading_97_SyncCell<T> {}
unsafe impl<T> Send for DrawShapeLastFading_97_SyncCell<T> {}

unsafe fn __static_init_DrawShapeLastFading_97() -> DrawShapeLastFading_97_SyncCell<*const c_void> {
    DrawShapeLastFading_97_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static DrawShapeLastFading_97: std::sync::OnceLock<DrawShapeLastFading_97_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastFading_97_get() -> &'static *const c_void {
    &DrawShapeLastFading_97.get_or_init(|| unsafe { __static_init_DrawShapeLastFading_97() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastFading_97_get_mut() -> &'static mut *const c_void {
    let cell = DrawShapeLastFading_97.get_or_init(|| unsafe { __static_init_DrawShapeLastFading_97() });
    &mut (*(cell as *const DrawShapeLastFading_97_SyncCell<*const c_void> as *mut DrawShapeLastFading_97_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawShapeLastGhost_98_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawShapeLastGhost_98_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawShapeLastGhost_98_SyncCell<T> {}
unsafe impl<T> Send for DrawShapeLastGhost_98_SyncCell<T> {}

unsafe fn __static_init_DrawShapeLastGhost_98() -> DrawShapeLastGhost_98_SyncCell<*const c_void> {
    DrawShapeLastGhost_98_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static DrawShapeLastGhost_98: std::sync::OnceLock<DrawShapeLastGhost_98_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastGhost_98_get() -> &'static *const c_void {
    &DrawShapeLastGhost_98.get_or_init(|| unsafe { __static_init_DrawShapeLastGhost_98() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastGhost_98_get_mut() -> &'static mut *const c_void {
    let cell = DrawShapeLastGhost_98.get_or_init(|| unsafe { __static_init_DrawShapeLastGhost_98() });
    &mut (*(cell as *const DrawShapeLastGhost_98_SyncCell<*const c_void> as *mut DrawShapeLastGhost_98_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawShapeLastObj_99_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawShapeLastObj_99_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawShapeLastObj_99_SyncCell<T> {}
unsafe impl<T> Send for DrawShapeLastObj_99_SyncCell<T> {}

unsafe fn __static_init_DrawShapeLastObj_99() -> DrawShapeLastObj_99_SyncCell<*const ObjectClass> {
    DrawShapeLastObj_99_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static DrawShapeLastObj_99: std::sync::OnceLock<DrawShapeLastObj_99_SyncCell<*const ObjectClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastObj_99_get() -> &'static *const ObjectClass {
    &DrawShapeLastObj_99.get_or_init(|| unsafe { __static_init_DrawShapeLastObj_99() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastObj_99_get_mut() -> &'static mut *const ObjectClass {
    let cell = DrawShapeLastObj_99.get_or_init(|| unsafe { __static_init_DrawShapeLastObj_99() });
    &mut (*(cell as *const DrawShapeLastObj_99_SyncCell<*const ObjectClass> as *mut DrawShapeLastObj_99_SyncCell<*const ObjectClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ExplosionCalls_100_SyncCell<T>(T);
impl<T> std::ops::Deref for ExplosionCalls_100_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ExplosionCalls_100_SyncCell<T> {}
unsafe impl<T> Send for ExplosionCalls_100_SyncCell<T> {}

unsafe fn __static_init_ExplosionCalls_100() -> ExplosionCalls_100_SyncCell<i32> {
    ExplosionCalls_100_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static ExplosionCalls_100: std::sync::OnceLock<ExplosionCalls_100_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ExplosionCalls_100_get() -> &'static i32 {
    &ExplosionCalls_100.get_or_init(|| unsafe { __static_init_ExplosionCalls_100() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ExplosionCalls_100_get_mut() -> &'static mut i32 {
    let cell = ExplosionCalls_100.get_or_init(|| unsafe { __static_init_ExplosionCalls_100() });
    &mut (*(cell as *const ExplosionCalls_100_SyncCell<i32> as *mut ExplosionCalls_100_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ExplosionLastCoord_101_SyncCell<T>(T);
impl<T> std::ops::Deref for ExplosionLastCoord_101_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ExplosionLastCoord_101_SyncCell<T> {}
unsafe impl<T> Send for ExplosionLastCoord_101_SyncCell<T> {}

unsafe fn __static_init_ExplosionLastCoord_101() -> ExplosionLastCoord_101_SyncCell<u32> {
    ExplosionLastCoord_101_SyncCell(unsafe {  0_u32 
    })
}

/// The static, initialised exactly once.
pub static ExplosionLastCoord_101: std::sync::OnceLock<ExplosionLastCoord_101_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ExplosionLastCoord_101_get() -> &'static u32 {
    &ExplosionLastCoord_101.get_or_init(|| unsafe { __static_init_ExplosionLastCoord_101() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ExplosionLastCoord_101_get_mut() -> &'static mut u32 {
    let cell = ExplosionLastCoord_101.get_or_init(|| unsafe { __static_init_ExplosionLastCoord_101() });
    &mut (*(cell as *const ExplosionLastCoord_101_SyncCell<u32> as *mut ExplosionLastCoord_101_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ExplosionLastStrength_102_SyncCell<T>(T);
impl<T> std::ops::Deref for ExplosionLastStrength_102_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ExplosionLastStrength_102_SyncCell<T> {}
unsafe impl<T> Send for ExplosionLastStrength_102_SyncCell<T> {}

unsafe fn __static_init_ExplosionLastStrength_102() -> ExplosionLastStrength_102_SyncCell<i32> {
    ExplosionLastStrength_102_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static ExplosionLastStrength_102: std::sync::OnceLock<ExplosionLastStrength_102_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ExplosionLastStrength_102_get() -> &'static i32 {
    &ExplosionLastStrength_102.get_or_init(|| unsafe { __static_init_ExplosionLastStrength_102() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ExplosionLastStrength_102_get_mut() -> &'static mut i32 {
    let cell = ExplosionLastStrength_102.get_or_init(|| unsafe { __static_init_ExplosionLastStrength_102() });
    &mut (*(cell as *const ExplosionLastStrength_102_SyncCell<i32> as *mut ExplosionLastStrength_102_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ExplosionLastWarhead_103_SyncCell<T>(T);
impl<T> std::ops::Deref for ExplosionLastWarhead_103_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ExplosionLastWarhead_103_SyncCell<T> {}
unsafe impl<T> Send for ExplosionLastWarhead_103_SyncCell<T> {}

unsafe fn __static_init_ExplosionLastWarhead_103() -> ExplosionLastWarhead_103_SyncCell<WarheadType> {
    ExplosionLastWarhead_103_SyncCell(unsafe {  WarheadType_WARHEAD_NONE 
    })
}

/// The static, initialised exactly once.
pub static ExplosionLastWarhead_103: std::sync::OnceLock<ExplosionLastWarhead_103_SyncCell<WarheadType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ExplosionLastWarhead_103_get() -> &'static WarheadType {
    &ExplosionLastWarhead_103.get_or_init(|| unsafe { __static_init_ExplosionLastWarhead_103() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ExplosionLastWarhead_103_get_mut() -> &'static mut WarheadType {
    let cell = ExplosionLastWarhead_103.get_or_init(|| unsafe { __static_init_ExplosionLastWarhead_103() });
    &mut (*(cell as *const ExplosionLastWarhead_103_SyncCell<WarheadType> as *mut ExplosionLastWarhead_103_SyncCell<WarheadType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ExplosionLastSource_104_SyncCell<T>(T);
impl<T> std::ops::Deref for ExplosionLastSource_104_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ExplosionLastSource_104_SyncCell<T> {}
unsafe impl<T> Send for ExplosionLastSource_104_SyncCell<T> {}

unsafe fn __static_init_ExplosionLastSource_104() -> ExplosionLastSource_104_SyncCell<*mut TechnoClass> {
    ExplosionLastSource_104_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static ExplosionLastSource_104: std::sync::OnceLock<ExplosionLastSource_104_SyncCell<*mut TechnoClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ExplosionLastSource_104_get() -> &'static *mut TechnoClass {
    &ExplosionLastSource_104.get_or_init(|| unsafe { __static_init_ExplosionLastSource_104() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ExplosionLastSource_104_get_mut() -> &'static mut *mut TechnoClass {
    let cell = ExplosionLastSource_104.get_or_init(|| unsafe { __static_init_ExplosionLastSource_104() });
    &mut (*(cell as *const ExplosionLastSource_104_SyncCell<*mut TechnoClass> as *mut ExplosionLastSource_104_SyncCell<*mut TechnoClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GlyphXPrintCalls_105_SyncCell<T>(T);
impl<T> std::ops::Deref for GlyphXPrintCalls_105_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GlyphXPrintCalls_105_SyncCell<T> {}
unsafe impl<T> Send for GlyphXPrintCalls_105_SyncCell<T> {}

unsafe fn __static_init_GlyphXPrintCalls_105() -> GlyphXPrintCalls_105_SyncCell<i32> {
    GlyphXPrintCalls_105_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static GlyphXPrintCalls_105: std::sync::OnceLock<GlyphXPrintCalls_105_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GlyphXPrintCalls_105_get() -> &'static i32 {
    &GlyphXPrintCalls_105.get_or_init(|| unsafe { __static_init_GlyphXPrintCalls_105() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GlyphXPrintCalls_105_get_mut() -> &'static mut i32 {
    let cell = GlyphXPrintCalls_105.get_or_init(|| unsafe { __static_init_GlyphXPrintCalls_105() });
    &mut (*(cell as *const GlyphXPrintCalls_105_SyncCell<i32> as *mut GlyphXPrintCalls_105_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShortenCalls_137_SyncCell<T>(T);
impl<T> std::ops::Deref for ShortenCalls_137_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShortenCalls_137_SyncCell<T> {}
unsafe impl<T> Send for ShortenCalls_137_SyncCell<T> {}

unsafe fn __static_init_ShortenCalls_137() -> ShortenCalls_137_SyncCell<i32> {
    ShortenCalls_137_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static ShortenCalls_137: std::sync::OnceLock<ShortenCalls_137_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShortenCalls_137_get() -> &'static i32 {
    &ShortenCalls_137.get_or_init(|| unsafe { __static_init_ShortenCalls_137() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShortenCalls_137_get_mut() -> &'static mut i32 {
    let cell = ShortenCalls_137.get_or_init(|| unsafe { __static_init_ShortenCalls_137() });
    &mut (*(cell as *const ShortenCalls_137_SyncCell<i32> as *mut ShortenCalls_137_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ExplosionVictim_138_SyncCell<T>(T);
impl<T> std::ops::Deref for ExplosionVictim_138_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ExplosionVictim_138_SyncCell<T> {}
unsafe impl<T> Send for ExplosionVictim_138_SyncCell<T> {}

unsafe fn __static_init_ExplosionVictim_138() -> ExplosionVictim_138_SyncCell<*mut c_void> {
    ExplosionVictim_138_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static ExplosionVictim_138: std::sync::OnceLock<ExplosionVictim_138_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ExplosionVictim_138_get() -> &'static *mut c_void {
    &ExplosionVictim_138.get_or_init(|| unsafe { __static_init_ExplosionVictim_138() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ExplosionVictim_138_get_mut() -> &'static mut *mut c_void {
    let cell = ExplosionVictim_138.get_or_init(|| unsafe { __static_init_ExplosionVictim_138() });
    &mut (*(cell as *const ExplosionVictim_138_SyncCell<*mut c_void> as *mut ExplosionVictim_138_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CombatAnimFixture_139_SyncCell<T>(T);
impl<T> std::ops::Deref for CombatAnimFixture_139_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CombatAnimFixture_139_SyncCell<T> {}
unsafe impl<T> Send for CombatAnimFixture_139_SyncCell<T> {}

unsafe fn __static_init_CombatAnimFixture_139() -> CombatAnimFixture_139_SyncCell<i32> {
    CombatAnimFixture_139_SyncCell(unsafe {  -1_i32 
    })
}

/// The static, initialised exactly once.
pub static CombatAnimFixture_139: std::sync::OnceLock<CombatAnimFixture_139_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CombatAnimFixture_139_get() -> &'static i32 {
    &CombatAnimFixture_139.get_or_init(|| unsafe { __static_init_CombatAnimFixture_139() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CombatAnimFixture_139_get_mut() -> &'static mut i32 {
    let cell = CombatAnimFixture_139.get_or_init(|| unsafe { __static_init_CombatAnimFixture_139() });
    &mut (*(cell as *const CombatAnimFixture_139_SyncCell<i32> as *mut CombatAnimFixture_139_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ANIM_POOL_SLOTS_140_SyncCell<T>(T);
impl<T> std::ops::Deref for ANIM_POOL_SLOTS_140_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ANIM_POOL_SLOTS_140_SyncCell<T> {}
unsafe impl<T> Send for ANIM_POOL_SLOTS_140_SyncCell<T> {}

unsafe fn __static_init_ANIM_POOL_SLOTS_140() -> ANIM_POOL_SLOTS_140_SyncCell<i32> {
    ANIM_POOL_SLOTS_140_SyncCell(unsafe {  32 
    })
}

/// The static, initialised exactly once.
pub static ANIM_POOL_SLOTS_140: std::sync::OnceLock<ANIM_POOL_SLOTS_140_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ANIM_POOL_SLOTS_140_get() -> &'static i32 {
    &ANIM_POOL_SLOTS_140.get_or_init(|| unsafe { __static_init_ANIM_POOL_SLOTS_140() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ANIM_POOL_SLOTS_140_get_mut() -> &'static mut i32 {
    let cell = ANIM_POOL_SLOTS_140.get_or_init(|| unsafe { __static_init_ANIM_POOL_SLOTS_140() });
    &mut (*(cell as *const ANIM_POOL_SLOTS_140_SyncCell<i32> as *mut ANIM_POOL_SLOTS_140_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AnimStorage_141_SyncCell<T>(T);
impl<T> std::ops::Deref for AnimStorage_141_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AnimStorage_141_SyncCell<T> {}
unsafe impl<T> Send for AnimStorage_141_SyncCell<T> {}

unsafe fn __static_init_AnimStorage_141() -> AnimStorage_141_SyncCell<[[u64; 128]; 32]> {
    AnimStorage_141_SyncCell(unsafe {  [[0_u64; 128]; 32] 
    })
}

/// The static, initialised exactly once.
pub static AnimStorage_141: std::sync::OnceLock<AnimStorage_141_SyncCell<[[u64; 128]; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AnimStorage_141_get() -> &'static [[u64; 128]; 32] {
    &AnimStorage_141.get_or_init(|| unsafe { __static_init_AnimStorage_141() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AnimStorage_141_get_mut() -> &'static mut [[u64; 128]; 32] {
    let cell = AnimStorage_141.get_or_init(|| unsafe { __static_init_AnimStorage_141() });
    &mut (*(cell as *const AnimStorage_141_SyncCell<[[u64; 128]; 32]> as *mut AnimStorage_141_SyncCell<[[u64; 128]; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AnimSlotUsed_142_SyncCell<T>(T);
impl<T> std::ops::Deref for AnimSlotUsed_142_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AnimSlotUsed_142_SyncCell<T> {}
unsafe impl<T> Send for AnimSlotUsed_142_SyncCell<T> {}

unsafe fn __static_init_AnimSlotUsed_142() -> AnimSlotUsed_142_SyncCell<[bool; 32]> {
    AnimSlotUsed_142_SyncCell(unsafe {  [false; 32] 
    })
}

/// The static, initialised exactly once.
pub static AnimSlotUsed_142: std::sync::OnceLock<AnimSlotUsed_142_SyncCell<[bool; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AnimSlotUsed_142_get() -> &'static [bool; 32] {
    &AnimSlotUsed_142.get_or_init(|| unsafe { __static_init_AnimSlotUsed_142() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AnimSlotUsed_142_get_mut() -> &'static mut [bool; 32] {
    let cell = AnimSlotUsed_142.get_or_init(|| unsafe { __static_init_AnimSlotUsed_142() });
    &mut (*(cell as *const AnimSlotUsed_142_SyncCell<[bool; 32]> as *mut AnimSlotUsed_142_SyncCell<[bool; 32]>)).0
}
pub unsafe fn Anim_Slot_Index_143(mut ptr: *const AnimClass) -> i32 {
    if (ptr).is_null() {
        return (-1_i32);
    }
    let mut raw_: *const u8 = (ptr as *const u8);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*ANIM_POOL_SLOTS_140_get_mut()))
        {
            'for_body: {
                if ((raw_)
                    == (((*AnimStorage_141_get_mut())
                        [(i) as usize]
                        .as_mut_ptr() as *const u8)))
                {
                    return (i);
                }
            }
            i.postfix_inc();
        }
    }
    return (-1_i32);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BulletTypeSlots_144_SyncCell<T>(T);
impl<T> std::ops::Deref for BulletTypeSlots_144_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BulletTypeSlots_144_SyncCell<T> {}
unsafe impl<T> Send for BulletTypeSlots_144_SyncCell<T> {}

unsafe fn __static_init_BulletTypeSlots_144() -> BulletTypeSlots_144_SyncCell<[BulletTypeClass; 32]> {
    BulletTypeSlots_144_SyncCell(unsafe { 
        std::array::from_fn::<_, 32, _>(|_| {
            let mut __v: BulletTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static BulletTypeSlots_144: std::sync::OnceLock<BulletTypeSlots_144_SyncCell<[BulletTypeClass; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BulletTypeSlots_144_get() -> &'static [BulletTypeClass; 32] {
    &BulletTypeSlots_144.get_or_init(|| unsafe { __static_init_BulletTypeSlots_144() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BulletTypeSlots_144_get_mut() -> &'static mut [BulletTypeClass; 32] {
    let cell = BulletTypeSlots_144.get_or_init(|| unsafe { __static_init_BulletTypeSlots_144() });
    &mut (*(cell as *const BulletTypeSlots_144_SyncCell<[BulletTypeClass; 32]> as *mut BulletTypeSlots_144_SyncCell<[BulletTypeClass; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AnimTypeSlots_145_SyncCell<T>(T);
impl<T> std::ops::Deref for AnimTypeSlots_145_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AnimTypeSlots_145_SyncCell<T> {}
unsafe impl<T> Send for AnimTypeSlots_145_SyncCell<T> {}

unsafe fn __static_init_AnimTypeSlots_145() -> AnimTypeSlots_145_SyncCell<[AnimTypeClass; 130]> {
    AnimTypeSlots_145_SyncCell(unsafe { 
        std::array::from_fn::<_, 130, _>(|_| {
            let mut __v: AnimTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static AnimTypeSlots_145: std::sync::OnceLock<AnimTypeSlots_145_SyncCell<[AnimTypeClass; 130]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AnimTypeSlots_145_get() -> &'static [AnimTypeClass; 130] {
    &AnimTypeSlots_145.get_or_init(|| unsafe { __static_init_AnimTypeSlots_145() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AnimTypeSlots_145_get_mut() -> &'static mut [AnimTypeClass; 130] {
    let cell = AnimTypeSlots_145.get_or_init(|| unsafe { __static_init_AnimTypeSlots_145() });
    &mut (*(cell as *const AnimTypeSlots_145_SyncCell<[AnimTypeClass; 130]> as *mut AnimTypeSlots_145_SyncCell<[AnimTypeClass; 130]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OverlayTypeSlots_146_SyncCell<T>(T);
impl<T> std::ops::Deref for OverlayTypeSlots_146_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OverlayTypeSlots_146_SyncCell<T> {}
unsafe impl<T> Send for OverlayTypeSlots_146_SyncCell<T> {}

unsafe fn __static_init_OverlayTypeSlots_146() -> OverlayTypeSlots_146_SyncCell<[OverlayTypeClass; 64]> {
    OverlayTypeSlots_146_SyncCell(unsafe { 
        std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static OverlayTypeSlots_146: std::sync::OnceLock<OverlayTypeSlots_146_SyncCell<[OverlayTypeClass; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OverlayTypeSlots_146_get() -> &'static [OverlayTypeClass; 64] {
    &OverlayTypeSlots_146.get_or_init(|| unsafe { __static_init_OverlayTypeSlots_146() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OverlayTypeSlots_146_get_mut() -> &'static mut [OverlayTypeClass; 64] {
    let cell = OverlayTypeSlots_146.get_or_init(|| unsafe { __static_init_OverlayTypeSlots_146() });
    &mut (*(cell as *const OverlayTypeSlots_146_SyncCell<[OverlayTypeClass; 64]> as *mut OverlayTypeSlots_146_SyncCell<[OverlayTypeClass; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FixtureRegistry_147_SyncCell<T>(T);
impl<T> std::ops::Deref for FixtureRegistry_147_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FixtureRegistry_147_SyncCell<T> {}
unsafe impl<T> Send for FixtureRegistry_147_SyncCell<T> {}

unsafe fn __static_init_FixtureRegistry_147() -> FixtureRegistry_147_SyncCell<[*mut ObjectClass; 128]> {
    FixtureRegistry_147_SyncCell(unsafe {  [std::ptr::null_mut(); 128] 
    })
}

/// The static, initialised exactly once.
pub static FixtureRegistry_147: std::sync::OnceLock<FixtureRegistry_147_SyncCell<[*mut ObjectClass; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FixtureRegistry_147_get() -> &'static [*mut ObjectClass; 128] {
    &FixtureRegistry_147.get_or_init(|| unsafe { __static_init_FixtureRegistry_147() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FixtureRegistry_147_get_mut() -> &'static mut [*mut ObjectClass; 128] {
    let cell = FixtureRegistry_147.get_or_init(|| unsafe { __static_init_FixtureRegistry_147() });
    &mut (*(cell as *const FixtureRegistry_147_SyncCell<[*mut ObjectClass; 128]> as *mut FixtureRegistry_147_SyncCell<[*mut ObjectClass; 128]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FixtureRegistryCount_148_SyncCell<T>(T);
impl<T> std::ops::Deref for FixtureRegistryCount_148_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FixtureRegistryCount_148_SyncCell<T> {}
unsafe impl<T> Send for FixtureRegistryCount_148_SyncCell<T> {}

unsafe fn __static_init_FixtureRegistryCount_148() -> FixtureRegistryCount_148_SyncCell<i32> {
    FixtureRegistryCount_148_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static FixtureRegistryCount_148: std::sync::OnceLock<FixtureRegistryCount_148_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FixtureRegistryCount_148_get() -> &'static i32 {
    &FixtureRegistryCount_148.get_or_init(|| unsafe { __static_init_FixtureRegistryCount_148() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FixtureRegistryCount_148_get_mut() -> &'static mut i32 {
    let cell = FixtureRegistryCount_148.get_or_init(|| unsafe { __static_init_FixtureRegistryCount_148() });
    &mut (*(cell as *const FixtureRegistryCount_148_SyncCell<i32> as *mut FixtureRegistryCount_148_SyncCell<i32>)).0
}
impl AnimPoolClass {
pub unsafe fn ID(this: *const Self, mut ptr: *const AnimClass) -> i32 {
        let mut slot: i32 = (unsafe { Anim_Slot_Index_143(ptr) });
        return (if ((slot) < (0)) { 0 } else { ((slot) + (1)) });
    }
pub unsafe fn Allocate(this: *mut Self) -> *mut c_void {
        (*this).AllocateCalls.postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*ANIM_POOL_SLOTS_140_get_mut()))
            {
                'for_body: {
                    if !((*AnimSlotUsed_142_get_mut())
                        [(i) as usize])
                    {
                        (*AnimSlotUsed_142_get_mut())
                            [(i) as usize] = true;
                        return ((*AnimStorage_141_get_mut())
                            [(i) as usize]
                            .as_mut_ptr() as *mut c_void);
                    }
                }
                i.postfix_inc();
            }
        }
        return std::ptr::null_mut();
    }
pub unsafe fn Free_All(this: *mut Self) -> i32 {
        (*this).FreeAllCalls.postfix_inc();
        let mut freed: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*ANIM_POOL_SLOTS_140_get_mut()))
            {
                'for_body: {
                    if (*AnimSlotUsed_142_get_mut())
                        [(i) as usize]
                    {
                        (*AnimSlotUsed_142_get_mut())
                            [(i) as usize] = false;
                        freed.postfix_inc();
                    }
                }
                i.postfix_inc();
            }
        }
        return (freed);
    }
pub unsafe fn Free(this: *mut Self, mut ptr: *mut AnimClass) {
        (*this).FreeCalls.postfix_inc();
        let mut slot: i32 = (unsafe { Anim_Slot_Index_143((ptr).cast_const()) });
        if ((slot) >= (0)) {
            (*AnimSlotUsed_142_get_mut())[(slot) as usize] =
                false;
        }
    }
pub unsafe fn Count(this: *const Self) -> i32 {
        let mut n: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*ANIM_POOL_SLOTS_140_get_mut()))
            {
                'for_body: {
                    if (*AnimSlotUsed_142_get_mut())
                        [(i) as usize]
                    {
                        n.postfix_inc();
                    }
                }
                i.postfix_inc();
            }
        }
        return (n);
    }
pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut AnimClass {
        let mut seen: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*ANIM_POOL_SLOTS_140_get_mut()))
            {
                'for_body: {
                    if (*AnimSlotUsed_142_get_mut())
                        [(i) as usize]
                    {
                        if ((seen) == (index)) {
                            return ((*AnimStorage_141_get_mut())[(i) as usize]
                                .as_mut_ptr()
                                as *mut AnimClass);
                        }
                        seen.postfix_inc();
                    }
                }
                i.postfix_inc();
            }
        }
        return std::ptr::null_mut();
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Anims_106_SyncCell<T>(T);
impl<T> std::ops::Deref for Anims_106_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Anims_106_SyncCell<T> {}
unsafe impl<T> Send for Anims_106_SyncCell<T> {}

unsafe fn __static_init_Anims_106() -> Anims_106_SyncCell<AnimPoolClass> {
    Anims_106_SyncCell(unsafe { 
        {
            let mut __v: AnimPoolClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Anims_106: std::sync::OnceLock<Anims_106_SyncCell<AnimPoolClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Anims_106_get() -> &'static AnimPoolClass {
    &Anims_106.get_or_init(|| unsafe { __static_init_Anims_106() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Anims_106_get_mut() -> &'static mut AnimPoolClass {
    let cell = Anims_106.get_or_init(|| unsafe { __static_init_Anims_106() });
    &mut (*(cell as *const Anims_106_SyncCell<AnimPoolClass> as *mut Anims_106_SyncCell<AnimPoolClass>)).0
}

pub unsafe fn AnimStub_TypeSlot_149(mut type_: i32) -> *mut AnimTypeClass {
    let mut idx: i32 = ((type_) + (1));
    if ((idx) < (0)) || ((idx) >= (130)) {
        return std::ptr::null_mut();
    }
    return (&mut (*AnimTypeSlots_145_get_mut())[(idx) as usize]
        as *mut AnimTypeClass);
}
impl OverlayTypeClass {
    pub unsafe fn As_Reference(mut type_: OverlayType) -> *mut OverlayTypeClass {
        let mut idx: i32 = ((type_ as i32) + (1));
        if ((idx) < (0)) {
            idx = 0;
        }
        if ((idx) >= (64)) {
            idx = 63;
        }
        return &mut ((*OverlayTypeSlots_146_get_mut())
            [(idx) as usize]);
    }
}
pub unsafe fn BulletStub_OverlaySlot_150(mut type_: i32) -> *mut OverlayTypeClass {
    let mut idx: i32 = ((type_) + (1));
    if ((idx) < (0)) || ((idx) >= (64)) {
        return std::ptr::null_mut();
    }
    return (&mut (*OverlayTypeSlots_146_get_mut())
        [(idx) as usize] as *mut OverlayTypeClass);
}
pub unsafe fn Stub_RegisterObject_151(mut obj: *mut ObjectClass) {
    if (obj).is_null() {
        return;
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i)
            < (*FixtureRegistryCount_148_get_mut()))
        {
            'for_body: {
                if (((*FixtureRegistry_147_get_mut())
                    [(i) as usize])
                    == (obj))
                {
                    return;
                }
            }
            i.postfix_inc();
        }
    }
    if ((*FixtureRegistryCount_148_get_mut()) < (128)) {
        (*FixtureRegistry_147_get_mut())
            [((*FixtureRegistryCount_148_get_mut())
                .postfix_inc()) as usize] = obj;
    }
}
pub unsafe fn Stub_UnregisterObject_152(mut obj: *mut ObjectClass) {
    {
        let mut i: i32 = 0;
        'loop_: while ((i)
            < (*FixtureRegistryCount_148_get_mut()))
        {
            'for_body: {
                if (((*FixtureRegistry_147_get_mut())
                    [(i) as usize])
                    == (obj))
                {
                    {
                        let mut j: i32 = ((i) + (1));
                        'loop__3: while ((j)
                            < (*FixtureRegistryCount_148_get_mut()))
                        {
                            'for_body_3: {
                                (*FixtureRegistry_147_get_mut())[((j) - (1)) as usize] = (*FixtureRegistry_147_get_mut())[(j) as usize];
                            }
                            j.postfix_inc();
                        }
                    }
                    (*FixtureRegistryCount_148_get_mut())
                        .postfix_dec();
                    return;
                }
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn Stub_ResetRegistry_153() {
    (*FixtureRegistryCount_148_get_mut()) = 0;
}
pub unsafe fn Registry_Find_154(mut target: i32) -> *mut ObjectClass {
    let mut kind: RTTIType = (unsafe { Target_Kind_7(target) });
    let mut val: i32 = ((unsafe { Target_Value_8(target) }) as i32);
    {
        let mut i: i32 = 0;
        'loop_: while ((i)
            < (*FixtureRegistryCount_148_get_mut()))
        {
            'for_body: {
                let mut obj: *mut ObjectClass =
                    (*FixtureRegistry_147_get_mut())
                        [(i) as usize];
                if (((*obj).RTTI as i32) == (kind as i32)) && (((*obj).ID) == (val)) {
                    return (obj);
                }
            }
            i.postfix_inc();
        }
    }
    if ((kind as i32) == (RTTIType_RTTI_ANIM as i32)) {
        if ((val) >= (1))
            && ((val) <= (*ANIM_POOL_SLOTS_140_get_mut()))
        {
            return ((*AnimStorage_141_get_mut())
                [((val) - (1)) as usize]
                .as_mut_ptr() as *mut ObjectClass);
        }
        return std::ptr::null_mut();
    }
    return std::ptr::null_mut();
}
pub unsafe fn As_Object_123(mut target: i32, mut check_active: bool) -> *mut ObjectClass {
    let mut object: *mut ObjectClass = (unsafe { Registry_Find_154(target) });
    if ((check_active) && (!((object).is_null()))) && (!((*object).IsActive != 0)) {
        object = std::ptr::null_mut();
    }
    return (object);
}
pub unsafe fn As_Aircraft_155(mut target: i32, mut check_active: bool) -> *mut AircraftClass {
    let mut aircraft: *mut AircraftClass = if (unsafe { Is_Target_Aircraft_13(target) }) {
        ((unsafe { Registry_Find_154(target) }) as *mut AircraftClass)
    } else {
        std::ptr::null_mut()
    };
    if ((check_active) && (!((aircraft).is_null()))) && (!((*aircraft).IsActive != 0)) {
        aircraft = std::ptr::null_mut();
    }
    return (aircraft);
}
pub unsafe fn As_Vessel_156(mut target: i32, mut check_active: bool) -> *mut VesselClass {
    let mut vessel: *mut VesselClass = if (unsafe { Is_Target_Vessel_11(target) }) {
        ((unsafe { Registry_Find_154(target) }) as *mut VesselClass)
    } else {
        std::ptr::null_mut()
    };
    if ((check_active) && (!((vessel).is_null()))) && (!((*vessel).IsActive != 0)) {
        vessel = std::ptr::null_mut();
    }
    return (vessel);
}
pub unsafe fn As_Animation_122(mut target: i32, mut check_active: bool) -> *mut AnimClass {
    let mut anim: *mut AnimClass = if (unsafe { Is_Target_Animation_14(target) }) {
        ((unsafe { Registry_Find_154(target) }) as *mut AnimClass)
    } else {
        std::ptr::null_mut()
    };
    if ((check_active) && (!((anim).is_null()))) && (!((*anim).IsActive != 0)) {
        anim = std::ptr::null_mut();
    }
    return (anim);
}
pub unsafe fn As_Building_89(mut target: i32, mut check_active: bool) -> *mut BuildingClass {
    let mut building: *mut BuildingClass = if (unsafe { Is_Target_Building_12(target) }) {
        ((unsafe { Registry_Find_154(target) }) as *mut BuildingClass)
    } else {
        std::ptr::null_mut()
    };
    if ((check_active) && (!((building).is_null()))) && (!((*building).IsActive != 0)) {
        building = std::ptr::null_mut();
    }
    return (building);
}
pub unsafe fn Target_Legal_121(mut target: i32) -> bool {
    if ((target) == (0 as i32)) {
        return (false);
    }
    let mut obj: *mut ObjectClass = (unsafe { As_Object_123(target, false) });
    if !(obj).is_null() {
        return (((*obj).IsActive as i32) != (0));
    }
    return (true);
}
pub unsafe fn As_Coord_78(mut target: i32) -> u32 {
    if (unsafe { Target_Legal_121(target) }) {
        if (unsafe { Is_Target_Cell_9(target) }) {
            let mut v: i32 = ((unsafe { Target_Value_8(target) }) as i32);
            let mut x: i32 = ((((v) & (4095)) << (4)) + (8));
            let mut y: i32 = (((((v) >> (12)) & (4095)) << (4)) + (8));
            return (unsafe { XY_Coord_26((x as u16), (y as u16)) });
        }
        let mut obj: *mut ObjectClass = (unsafe { As_Object_123(target, true) });
        if !((obj).is_null()) {
            return (unsafe { ObjectClass::Target_Coord(&raw const (*(obj).cast_const())) });
        }
    }
    return (0_u32);
}
pub unsafe fn As_Target_157(mut cell: i16) -> i32 {
    let mut x: i32 = (unsafe { Cell_X_24(cell) });
    let mut y: i32 = (unsafe { Cell_Y_25(cell) });
    x <<= 4;
    y <<= 4;
    x += 8;
    y += 8;
    return (unsafe { Build_Target_6(RTTIType_RTTI_CELL, (((y) << (12)) | (x))) });
}
pub unsafe fn As_Target_158(mut coord: u32) -> i32 {
    let mut x: i32 = ((unsafe { Coord_X_22(coord) }) as i32);
    let mut y: i32 = ((unsafe { Coord_Y_23(coord) }) as i32);
    x >>= 4;
    y >>= 4;
    return (unsafe { Build_Target_6(RTTIType_RTTI_CELL, (((y) << (12)) | (x))) });
}
pub unsafe fn CC_Draw_Shape_129(
    mut object: *const ObjectClass,
    mut shapefile: *const c_void,
    mut shapenum: i32,
    mut x: i32,
    mut y: i32,
    mut window: WindowNumberType,
    mut flags: i32,
    mut fadingdata: *const c_void,
    mut ghostdata: *const c_void,
    mut rotation: u8,
    mut virtualscale: i64,
    mut width: i32,
    mut height: i32,
) {
    (*DrawShapeCalls_90_get_mut()).postfix_inc();
    (*DrawShapeLastObj_99_get_mut()) = object;
    (*DrawShapeLastShape_96_get_mut()) = shapefile;
    (*DrawShapeLastNum_93_get_mut()) = shapenum;
    (*DrawShapeLastX_91_get_mut()) = x;
    (*DrawShapeLastY_92_get_mut()) = y;
    (*DrawShapeLastWindow_94_get_mut()) = (window as i32);
    (*DrawShapeLastFlags_95_get_mut()) = flags;
    (*DrawShapeLastFading_97_get_mut()) = fadingdata;
    (*DrawShapeLastGhost_98_get_mut()) = ghostdata;
}
pub unsafe fn Explosion_Damage_159(
    mut coord: u32,
    mut strength: i32,
    mut source: *mut TechnoClass,
    mut warhead: WarheadType,
) {
    (*ExplosionCalls_100_get_mut()).postfix_inc();
    (*ExplosionLastCoord_101_get_mut()) = coord;
    (*ExplosionLastStrength_102_get_mut()) = strength;
    (*ExplosionLastSource_104_get_mut()) = source;
    (*ExplosionLastWarhead_103_get_mut()) = warhead;
    if !((*ExplosionVictim_138_get_mut()).is_null()) {
        (*((*ExplosionVictim_138_get_mut())
            as *mut ObjectClass))
            .IsActive = (false as u32);
    }
}
pub unsafe fn Combat_Anim_160(
    mut damage: i32,
    mut warhead: WarheadType,
    mut land: LandType,
) -> AnimType {
    return ((*CombatAnimFixture_139_get_mut()) as AnimType);
}
pub unsafe fn GlyphX_Debug_Print_132(mut message: *const c_char) {
    (*GlyphXPrintCalls_105_get_mut()).postfix_inc();
}
pub unsafe fn BulletStub_SetExplosionVictim_161(mut victim: *mut c_void) {
    (*ExplosionVictim_138_get_mut()) = victim;
}
pub unsafe fn BulletStub_SetCombatAnim_162(mut anim: i32) {
    (*CombatAnimFixture_139_get_mut()) = anim;
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameSpeed_113_SyncCell<T>(T);
impl<T> std::ops::Deref for GameSpeed_113_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameSpeed_113_SyncCell<T> {}
unsafe impl<T> Send for GameSpeed_113_SyncCell<T> {}

unsafe fn __static_init_GameSpeed_113() -> GameSpeed_113_SyncCell<i32> {
    GameSpeed_113_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static GameSpeed_113: std::sync::OnceLock<GameSpeed_113_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameSpeed_113_get() -> &'static i32 {
    &GameSpeed_113.get_or_init(|| unsafe { __static_init_GameSpeed_113() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameSpeed_113_get_mut() -> &'static mut i32 {
    let cell = GameSpeed_113.get_or_init(|| unsafe { __static_init_GameSpeed_113() });
    &mut (*(cell as *const GameSpeed_113_SyncCell<i32> as *mut GameSpeed_113_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IsTheaterShape_112_SyncCell<T>(T);
impl<T> std::ops::Deref for IsTheaterShape_112_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IsTheaterShape_112_SyncCell<T> {}
unsafe impl<T> Send for IsTheaterShape_112_SyncCell<T> {}

unsafe fn __static_init_IsTheaterShape_112() -> IsTheaterShape_112_SyncCell<bool> {
    IsTheaterShape_112_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static IsTheaterShape_112: std::sync::OnceLock<IsTheaterShape_112_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IsTheaterShape_112_get() -> &'static bool {
    &IsTheaterShape_112.get_or_init(|| unsafe { __static_init_IsTheaterShape_112() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IsTheaterShape_112_get_mut() -> &'static mut bool {
    let cell = IsTheaterShape_112.get_or_init(|| unsafe { __static_init_IsTheaterShape_112() });
    &mut (*(cell as *const IsTheaterShape_112_SyncCell<bool> as *mut IsTheaterShape_112_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Options_117_SyncCell<T>(T);
impl<T> std::ops::Deref for Options_117_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Options_117_SyncCell<T> {}
unsafe impl<T> Send for Options_117_SyncCell<T> {}

unsafe fn __static_init_Options_117() -> Options_117_SyncCell<OptionsClass> {
    Options_117_SyncCell(unsafe { 
        {
            let mut __v: OptionsClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Options_117: std::sync::OnceLock<Options_117_SyncCell<OptionsClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Options_117_get() -> &'static OptionsClass {
    &Options_117.get_or_init(|| unsafe { __static_init_Options_117() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Options_117_get_mut() -> &'static mut OptionsClass {
    let cell = Options_117.get_or_init(|| unsafe { __static_init_Options_117() });
    &mut (*(cell as *const Options_117_SyncCell<OptionsClass> as *mut Options_117_SyncCell<OptionsClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ColorRemaps_118_SyncCell<T>(T);
impl<T> std::ops::Deref for ColorRemaps_118_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ColorRemaps_118_SyncCell<T> {}
unsafe impl<T> Send for ColorRemaps_118_SyncCell<T> {}

unsafe fn __static_init_ColorRemaps_118() -> ColorRemaps_118_SyncCell<[ColorRemapClass; 16]> {
    ColorRemaps_118_SyncCell(unsafe { 
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: ColorRemapClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static ColorRemaps_118: std::sync::OnceLock<ColorRemaps_118_SyncCell<[ColorRemapClass; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ColorRemaps_118_get() -> &'static [ColorRemapClass; 16] {
    &ColorRemaps_118.get_or_init(|| unsafe { __static_init_ColorRemaps_118() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ColorRemaps_118_get_mut() -> &'static mut [ColorRemapClass; 16] {
    let cell = ColorRemaps_118.get_or_init(|| unsafe { __static_init_ColorRemaps_118() });
    &mut (*(cell as *const ColorRemaps_118_SyncCell<[ColorRemapClass; 16]> as *mut ColorRemaps_118_SyncCell<[ColorRemapClass; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HousePointerFixture_163_SyncCell<T>(T);
impl<T> std::ops::Deref for HousePointerFixture_163_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HousePointerFixture_163_SyncCell<T> {}
unsafe impl<T> Send for HousePointerFixture_163_SyncCell<T> {}

unsafe fn __static_init_HousePointerFixture_163() -> HousePointerFixture_163_SyncCell<*mut HouseClass> {
    HousePointerFixture_163_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static HousePointerFixture_163: std::sync::OnceLock<HousePointerFixture_163_SyncCell<*mut HouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HousePointerFixture_163_get() -> &'static *mut HouseClass {
    &HousePointerFixture_163.get_or_init(|| unsafe { __static_init_HousePointerFixture_163() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HousePointerFixture_163_get_mut() -> &'static mut *mut HouseClass {
    let cell = HousePointerFixture_163.get_or_init(|| unsafe { __static_init_HousePointerFixture_163() });
    &mut (*(cell as *const HousePointerFixture_163_SyncCell<*mut HouseClass> as *mut HousePointerFixture_163_SyncCell<*mut HouseClass>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SoundEffectCalls_164_SyncCell<T>(T);
impl<T> std::ops::Deref for SoundEffectCalls_164_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SoundEffectCalls_164_SyncCell<T> {}
unsafe impl<T> Send for SoundEffectCalls_164_SyncCell<T> {}

unsafe fn __static_init_SoundEffectCalls_164() -> SoundEffectCalls_164_SyncCell<i32> {
    SoundEffectCalls_164_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static SoundEffectCalls_164: std::sync::OnceLock<SoundEffectCalls_164_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SoundEffectCalls_164_get() -> &'static i32 {
    &SoundEffectCalls_164.get_or_init(|| unsafe { __static_init_SoundEffectCalls_164() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SoundEffectCalls_164_get_mut() -> &'static mut i32 {
    let cell = SoundEffectCalls_164.get_or_init(|| unsafe { __static_init_SoundEffectCalls_164() });
    &mut (*(cell as *const SoundEffectCalls_164_SyncCell<i32> as *mut SoundEffectCalls_164_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SoundLastSound_165_SyncCell<T>(T);
impl<T> std::ops::Deref for SoundLastSound_165_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SoundLastSound_165_SyncCell<T> {}
unsafe impl<T> Send for SoundLastSound_165_SyncCell<T> {}

unsafe fn __static_init_SoundLastSound_165() -> SoundLastSound_165_SyncCell<VocType> {
    SoundLastSound_165_SyncCell(unsafe {  VocType_VOC_NONE 
    })
}

/// The static, initialised exactly once.
pub static SoundLastSound_165: std::sync::OnceLock<SoundLastSound_165_SyncCell<VocType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SoundLastSound_165_get() -> &'static VocType {
    &SoundLastSound_165.get_or_init(|| unsafe { __static_init_SoundLastSound_165() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SoundLastSound_165_get_mut() -> &'static mut VocType {
    let cell = SoundLastSound_165.get_or_init(|| unsafe { __static_init_SoundLastSound_165() });
    &mut (*(cell as *const SoundLastSound_165_SyncCell<VocType> as *mut SoundLastSound_165_SyncCell<VocType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SoundLastCoord_166_SyncCell<T>(T);
impl<T> std::ops::Deref for SoundLastCoord_166_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SoundLastCoord_166_SyncCell<T> {}
unsafe impl<T> Send for SoundLastCoord_166_SyncCell<T> {}

unsafe fn __static_init_SoundLastCoord_166() -> SoundLastCoord_166_SyncCell<u32> {
    SoundLastCoord_166_SyncCell(unsafe {  0_u32 
    })
}

/// The static, initialised exactly once.
pub static SoundLastCoord_166: std::sync::OnceLock<SoundLastCoord_166_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SoundLastCoord_166_get() -> &'static u32 {
    &SoundLastCoord_166.get_or_init(|| unsafe { __static_init_SoundLastCoord_166() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SoundLastCoord_166_get_mut() -> &'static mut u32 {
    let cell = SoundLastCoord_166.get_or_init(|| unsafe { __static_init_SoundLastCoord_166() });
    &mut (*(cell as *const SoundLastCoord_166_SyncCell<u32> as *mut SoundLastCoord_166_SyncCell<u32>)).0
}
pub unsafe fn Sound_Effect_133(mut sound: VocType, mut coord: u32) {
    (*SoundEffectCalls_164_get_mut()).postfix_inc();
    (*SoundLastSound_165_get_mut()) = sound;
    (*SoundLastCoord_166_get_mut()) = coord;
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PercentChanceCalls_167_SyncCell<T>(T);
impl<T> std::ops::Deref for PercentChanceCalls_167_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PercentChanceCalls_167_SyncCell<T> {}
unsafe impl<T> Send for PercentChanceCalls_167_SyncCell<T> {}

unsafe fn __static_init_PercentChanceCalls_167() -> PercentChanceCalls_167_SyncCell<i32> {
    PercentChanceCalls_167_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static PercentChanceCalls_167: std::sync::OnceLock<PercentChanceCalls_167_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PercentChanceCalls_167_get() -> &'static i32 {
    &PercentChanceCalls_167.get_or_init(|| unsafe { __static_init_PercentChanceCalls_167() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PercentChanceCalls_167_get_mut() -> &'static mut i32 {
    let cell = PercentChanceCalls_167.get_or_init(|| unsafe { __static_init_PercentChanceCalls_167() });
    &mut (*(cell as *const PercentChanceCalls_167_SyncCell<i32> as *mut PercentChanceCalls_167_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PercentChanceLast_168_SyncCell<T>(T);
impl<T> std::ops::Deref for PercentChanceLast_168_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PercentChanceLast_168_SyncCell<T> {}
unsafe impl<T> Send for PercentChanceLast_168_SyncCell<T> {}

unsafe fn __static_init_PercentChanceLast_168() -> PercentChanceLast_168_SyncCell<i32> {
    PercentChanceLast_168_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static PercentChanceLast_168: std::sync::OnceLock<PercentChanceLast_168_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PercentChanceLast_168_get() -> &'static i32 {
    &PercentChanceLast_168.get_or_init(|| unsafe { __static_init_PercentChanceLast_168() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PercentChanceLast_168_get_mut() -> &'static mut i32 {
    let cell = PercentChanceLast_168.get_or_init(|| unsafe { __static_init_PercentChanceLast_168() });
    &mut (*(cell as *const PercentChanceLast_168_SyncCell<i32> as *mut PercentChanceLast_168_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PercentChanceFixture_169_SyncCell<T>(T);
impl<T> std::ops::Deref for PercentChanceFixture_169_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PercentChanceFixture_169_SyncCell<T> {}
unsafe impl<T> Send for PercentChanceFixture_169_SyncCell<T> {}

unsafe fn __static_init_PercentChanceFixture_169() -> PercentChanceFixture_169_SyncCell<bool> {
    PercentChanceFixture_169_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static PercentChanceFixture_169: std::sync::OnceLock<PercentChanceFixture_169_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PercentChanceFixture_169_get() -> &'static bool {
    &PercentChanceFixture_169.get_or_init(|| unsafe { __static_init_PercentChanceFixture_169() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PercentChanceFixture_169_get_mut() -> &'static mut bool {
    let cell = PercentChanceFixture_169.get_or_init(|| unsafe { __static_init_PercentChanceFixture_169() });
    &mut (*(cell as *const PercentChanceFixture_169_SyncCell<bool> as *mut PercentChanceFixture_169_SyncCell<bool>)).0
}
pub unsafe fn Percent_Chance_134(mut percent: i32) -> bool {
    (*PercentChanceCalls_167_get_mut()).postfix_inc();
    (*PercentChanceLast_168_get_mut()) = percent;
    return (*PercentChanceFixture_169_get_mut());
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShakeScreenCalls_170_SyncCell<T>(T);
impl<T> std::ops::Deref for ShakeScreenCalls_170_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShakeScreenCalls_170_SyncCell<T> {}
unsafe impl<T> Send for ShakeScreenCalls_170_SyncCell<T> {}

unsafe fn __static_init_ShakeScreenCalls_170() -> ShakeScreenCalls_170_SyncCell<i32> {
    ShakeScreenCalls_170_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static ShakeScreenCalls_170: std::sync::OnceLock<ShakeScreenCalls_170_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShakeScreenCalls_170_get() -> &'static i32 {
    &ShakeScreenCalls_170.get_or_init(|| unsafe { __static_init_ShakeScreenCalls_170() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShakeScreenCalls_170_get_mut() -> &'static mut i32 {
    let cell = ShakeScreenCalls_170.get_or_init(|| unsafe { __static_init_ShakeScreenCalls_170() });
    &mut (*(cell as *const ShakeScreenCalls_170_SyncCell<i32> as *mut ShakeScreenCalls_170_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShakeScreenLast_171_SyncCell<T>(T);
impl<T> std::ops::Deref for ShakeScreenLast_171_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShakeScreenLast_171_SyncCell<T> {}
unsafe impl<T> Send for ShakeScreenLast_171_SyncCell<T> {}

unsafe fn __static_init_ShakeScreenLast_171() -> ShakeScreenLast_171_SyncCell<i32> {
    ShakeScreenLast_171_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static ShakeScreenLast_171: std::sync::OnceLock<ShakeScreenLast_171_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShakeScreenLast_171_get() -> &'static i32 {
    &ShakeScreenLast_171.get_or_init(|| unsafe { __static_init_ShakeScreenLast_171() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShakeScreenLast_171_get_mut() -> &'static mut i32 {
    let cell = ShakeScreenLast_171.get_or_init(|| unsafe { __static_init_ShakeScreenLast_171() });
    &mut (*(cell as *const ShakeScreenLast_171_SyncCell<i32> as *mut ShakeScreenLast_171_SyncCell<i32>)).0
}
pub unsafe fn Shake_The_Screen_136(mut intensity: i32) {
    (*ShakeScreenCalls_170_get_mut()).postfix_inc();
    (*ShakeScreenLast_171_get_mut()) = intensity;
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WideAreaCalls_172_SyncCell<T>(T);
impl<T> std::ops::Deref for WideAreaCalls_172_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WideAreaCalls_172_SyncCell<T> {}
unsafe impl<T> Send for WideAreaCalls_172_SyncCell<T> {}

unsafe fn __static_init_WideAreaCalls_172() -> WideAreaCalls_172_SyncCell<i32> {
    WideAreaCalls_172_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static WideAreaCalls_172: std::sync::OnceLock<WideAreaCalls_172_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WideAreaCalls_172_get() -> &'static i32 {
    &WideAreaCalls_172.get_or_init(|| unsafe { __static_init_WideAreaCalls_172() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WideAreaCalls_172_get_mut() -> &'static mut i32 {
    let cell = WideAreaCalls_172.get_or_init(|| unsafe { __static_init_WideAreaCalls_172() });
    &mut (*(cell as *const WideAreaCalls_172_SyncCell<i32> as *mut WideAreaCalls_172_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WideAreaLastCoord_173_SyncCell<T>(T);
impl<T> std::ops::Deref for WideAreaLastCoord_173_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WideAreaLastCoord_173_SyncCell<T> {}
unsafe impl<T> Send for WideAreaLastCoord_173_SyncCell<T> {}

unsafe fn __static_init_WideAreaLastCoord_173() -> WideAreaLastCoord_173_SyncCell<u32> {
    WideAreaLastCoord_173_SyncCell(unsafe {  0_u32 
    })
}

/// The static, initialised exactly once.
pub static WideAreaLastCoord_173: std::sync::OnceLock<WideAreaLastCoord_173_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WideAreaLastCoord_173_get() -> &'static u32 {
    &WideAreaLastCoord_173.get_or_init(|| unsafe { __static_init_WideAreaLastCoord_173() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WideAreaLastCoord_173_get_mut() -> &'static mut u32 {
    let cell = WideAreaLastCoord_173.get_or_init(|| unsafe { __static_init_WideAreaLastCoord_173() });
    &mut (*(cell as *const WideAreaLastCoord_173_SyncCell<u32> as *mut WideAreaLastCoord_173_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WideAreaLastRadius_174_SyncCell<T>(T);
impl<T> std::ops::Deref for WideAreaLastRadius_174_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WideAreaLastRadius_174_SyncCell<T> {}
unsafe impl<T> Send for WideAreaLastRadius_174_SyncCell<T> {}

unsafe fn __static_init_WideAreaLastRadius_174() -> WideAreaLastRadius_174_SyncCell<i32> {
    WideAreaLastRadius_174_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static WideAreaLastRadius_174: std::sync::OnceLock<WideAreaLastRadius_174_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WideAreaLastRadius_174_get() -> &'static i32 {
    &WideAreaLastRadius_174.get_or_init(|| unsafe { __static_init_WideAreaLastRadius_174() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WideAreaLastRadius_174_get_mut() -> &'static mut i32 {
    let cell = WideAreaLastRadius_174.get_or_init(|| unsafe { __static_init_WideAreaLastRadius_174() });
    &mut (*(cell as *const WideAreaLastRadius_174_SyncCell<i32> as *mut WideAreaLastRadius_174_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WideAreaLastDamage_175_SyncCell<T>(T);
impl<T> std::ops::Deref for WideAreaLastDamage_175_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WideAreaLastDamage_175_SyncCell<T> {}
unsafe impl<T> Send for WideAreaLastDamage_175_SyncCell<T> {}

unsafe fn __static_init_WideAreaLastDamage_175() -> WideAreaLastDamage_175_SyncCell<i32> {
    WideAreaLastDamage_175_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static WideAreaLastDamage_175: std::sync::OnceLock<WideAreaLastDamage_175_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WideAreaLastDamage_175_get() -> &'static i32 {
    &WideAreaLastDamage_175.get_or_init(|| unsafe { __static_init_WideAreaLastDamage_175() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WideAreaLastDamage_175_get_mut() -> &'static mut i32 {
    let cell = WideAreaLastDamage_175.get_or_init(|| unsafe { __static_init_WideAreaLastDamage_175() });
    &mut (*(cell as *const WideAreaLastDamage_175_SyncCell<i32> as *mut WideAreaLastDamage_175_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WideAreaLastSource_176_SyncCell<T>(T);
impl<T> std::ops::Deref for WideAreaLastSource_176_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WideAreaLastSource_176_SyncCell<T> {}
unsafe impl<T> Send for WideAreaLastSource_176_SyncCell<T> {}

unsafe fn __static_init_WideAreaLastSource_176() -> WideAreaLastSource_176_SyncCell<*mut TechnoClass> {
    WideAreaLastSource_176_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static WideAreaLastSource_176: std::sync::OnceLock<WideAreaLastSource_176_SyncCell<*mut TechnoClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WideAreaLastSource_176_get() -> &'static *mut TechnoClass {
    &WideAreaLastSource_176.get_or_init(|| unsafe { __static_init_WideAreaLastSource_176() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WideAreaLastSource_176_get_mut() -> &'static mut *mut TechnoClass {
    let cell = WideAreaLastSource_176.get_or_init(|| unsafe { __static_init_WideAreaLastSource_176() });
    &mut (*(cell as *const WideAreaLastSource_176_SyncCell<*mut TechnoClass> as *mut WideAreaLastSource_176_SyncCell<*mut TechnoClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WideAreaLastWarhead_177_SyncCell<T>(T);
impl<T> std::ops::Deref for WideAreaLastWarhead_177_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WideAreaLastWarhead_177_SyncCell<T> {}
unsafe impl<T> Send for WideAreaLastWarhead_177_SyncCell<T> {}

unsafe fn __static_init_WideAreaLastWarhead_177() -> WideAreaLastWarhead_177_SyncCell<WarheadType> {
    WideAreaLastWarhead_177_SyncCell(unsafe {  WarheadType_WARHEAD_NONE 
    })
}

/// The static, initialised exactly once.
pub static WideAreaLastWarhead_177: std::sync::OnceLock<WideAreaLastWarhead_177_SyncCell<WarheadType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WideAreaLastWarhead_177_get() -> &'static WarheadType {
    &WideAreaLastWarhead_177.get_or_init(|| unsafe { __static_init_WideAreaLastWarhead_177() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WideAreaLastWarhead_177_get_mut() -> &'static mut WarheadType {
    let cell = WideAreaLastWarhead_177.get_or_init(|| unsafe { __static_init_WideAreaLastWarhead_177() });
    &mut (*(cell as *const WideAreaLastWarhead_177_SyncCell<WarheadType> as *mut WideAreaLastWarhead_177_SyncCell<WarheadType>)).0
}
pub unsafe fn Wide_Area_Damage_135(
    mut coord: u32,
    mut radius: i32,
    mut damage: i32,
    mut source: *mut TechnoClass,
    mut warhead: WarheadType,
) {
    (*WideAreaCalls_172_get_mut()).postfix_inc();
    (*WideAreaLastCoord_173_get_mut()) = coord;
    (*WideAreaLastRadius_174_get_mut()) = radius;
    (*WideAreaLastDamage_175_get_mut()) = damage;
    (*WideAreaLastSource_176_get_mut()) = source;
    (*WideAreaLastWarhead_177_get_mut()) = warhead;
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BuildFrameCountCalls_178_SyncCell<T>(T);
impl<T> std::ops::Deref for BuildFrameCountCalls_178_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BuildFrameCountCalls_178_SyncCell<T> {}
unsafe impl<T> Send for BuildFrameCountCalls_178_SyncCell<T> {}

unsafe fn __static_init_BuildFrameCountCalls_178() -> BuildFrameCountCalls_178_SyncCell<i32> {
    BuildFrameCountCalls_178_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static BuildFrameCountCalls_178: std::sync::OnceLock<BuildFrameCountCalls_178_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BuildFrameCountCalls_178_get() -> &'static i32 {
    &BuildFrameCountCalls_178.get_or_init(|| unsafe { __static_init_BuildFrameCountCalls_178() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BuildFrameCountCalls_178_get_mut() -> &'static mut i32 {
    let cell = BuildFrameCountCalls_178.get_or_init(|| unsafe { __static_init_BuildFrameCountCalls_178() });
    &mut (*(cell as *const BuildFrameCountCalls_178_SyncCell<i32> as *mut BuildFrameCountCalls_178_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BuildFrameCountFixture_179_SyncCell<T>(T);
impl<T> std::ops::Deref for BuildFrameCountFixture_179_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BuildFrameCountFixture_179_SyncCell<T> {}
unsafe impl<T> Send for BuildFrameCountFixture_179_SyncCell<T> {}

unsafe fn __static_init_BuildFrameCountFixture_179() -> BuildFrameCountFixture_179_SyncCell<i32> {
    BuildFrameCountFixture_179_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static BuildFrameCountFixture_179: std::sync::OnceLock<BuildFrameCountFixture_179_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BuildFrameCountFixture_179_get() -> &'static i32 {
    &BuildFrameCountFixture_179.get_or_init(|| unsafe { __static_init_BuildFrameCountFixture_179() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BuildFrameCountFixture_179_get_mut() -> &'static mut i32 {
    let cell = BuildFrameCountFixture_179.get_or_init(|| unsafe { __static_init_BuildFrameCountFixture_179() });
    &mut (*(cell as *const BuildFrameCountFixture_179_SyncCell<i32> as *mut BuildFrameCountFixture_179_SyncCell<i32>)).0
}
pub unsafe fn Get_Build_Frame_Count_120(mut shape: *const c_void) -> i32 {
    (*BuildFrameCountCalls_178_get_mut()).postfix_inc();
    return (*BuildFrameCountFixture_179_get_mut());
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BuildFrameHeightCalls_180_SyncCell<T>(T);
impl<T> std::ops::Deref for BuildFrameHeightCalls_180_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BuildFrameHeightCalls_180_SyncCell<T> {}
unsafe impl<T> Send for BuildFrameHeightCalls_180_SyncCell<T> {}

unsafe fn __static_init_BuildFrameHeightCalls_180() -> BuildFrameHeightCalls_180_SyncCell<i32> {
    BuildFrameHeightCalls_180_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static BuildFrameHeightCalls_180: std::sync::OnceLock<BuildFrameHeightCalls_180_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BuildFrameHeightCalls_180_get() -> &'static i32 {
    &BuildFrameHeightCalls_180.get_or_init(|| unsafe { __static_init_BuildFrameHeightCalls_180() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BuildFrameHeightCalls_180_get_mut() -> &'static mut i32 {
    let cell = BuildFrameHeightCalls_180.get_or_init(|| unsafe { __static_init_BuildFrameHeightCalls_180() });
    &mut (*(cell as *const BuildFrameHeightCalls_180_SyncCell<i32> as *mut BuildFrameHeightCalls_180_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BuildFrameHeightFixture_181_SyncCell<T>(T);
impl<T> std::ops::Deref for BuildFrameHeightFixture_181_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BuildFrameHeightFixture_181_SyncCell<T> {}
unsafe impl<T> Send for BuildFrameHeightFixture_181_SyncCell<T> {}

unsafe fn __static_init_BuildFrameHeightFixture_181() -> BuildFrameHeightFixture_181_SyncCell<i32> {
    BuildFrameHeightFixture_181_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static BuildFrameHeightFixture_181: std::sync::OnceLock<BuildFrameHeightFixture_181_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BuildFrameHeightFixture_181_get() -> &'static i32 {
    &BuildFrameHeightFixture_181.get_or_init(|| unsafe { __static_init_BuildFrameHeightFixture_181() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BuildFrameHeightFixture_181_get_mut() -> &'static mut i32 {
    let cell = BuildFrameHeightFixture_181.get_or_init(|| unsafe { __static_init_BuildFrameHeightFixture_181() });
    &mut (*(cell as *const BuildFrameHeightFixture_181_SyncCell<i32> as *mut BuildFrameHeightFixture_181_SyncCell<i32>)).0
}
pub unsafe fn Get_Build_Frame_Height_128(mut shape: *const c_void) -> i32 {
    (*BuildFrameHeightCalls_180_get_mut()).postfix_inc();
    return (*BuildFrameHeightFixture_181_get_mut());
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FileTimeCalls_182_SyncCell<T>(T);
impl<T> std::ops::Deref for FileTimeCalls_182_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FileTimeCalls_182_SyncCell<T> {}
unsafe impl<T> Send for FileTimeCalls_182_SyncCell<T> {}

unsafe fn __static_init_FileTimeCalls_182() -> FileTimeCalls_182_SyncCell<i32> {
    FileTimeCalls_182_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static FileTimeCalls_182: std::sync::OnceLock<FileTimeCalls_182_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FileTimeCalls_182_get() -> &'static i32 {
    &FileTimeCalls_182.get_or_init(|| unsafe { __static_init_FileTimeCalls_182() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FileTimeCalls_182_get_mut() -> &'static mut i32 {
    let cell = FileTimeCalls_182.get_or_init(|| unsafe { __static_init_FileTimeCalls_182() });
    &mut (*(cell as *const FileTimeCalls_182_SyncCell<i32> as *mut FileTimeCalls_182_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FileTimeLowFixture_183_SyncCell<T>(T);
impl<T> std::ops::Deref for FileTimeLowFixture_183_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FileTimeLowFixture_183_SyncCell<T> {}
unsafe impl<T> Send for FileTimeLowFixture_183_SyncCell<T> {}

unsafe fn __static_init_FileTimeLowFixture_183() -> FileTimeLowFixture_183_SyncCell<u64> {
    FileTimeLowFixture_183_SyncCell(unsafe {  0_u64 
    })
}

/// The static, initialised exactly once.
pub static FileTimeLowFixture_183: std::sync::OnceLock<FileTimeLowFixture_183_SyncCell<u64>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FileTimeLowFixture_183_get() -> &'static u64 {
    &FileTimeLowFixture_183.get_or_init(|| unsafe { __static_init_FileTimeLowFixture_183() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FileTimeLowFixture_183_get_mut() -> &'static mut u64 {
    let cell = FileTimeLowFixture_183.get_or_init(|| unsafe { __static_init_FileTimeLowFixture_183() });
    &mut (*(cell as *const FileTimeLowFixture_183_SyncCell<u64> as *mut FileTimeLowFixture_183_SyncCell<u64>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FileTimeHighFixture_184_SyncCell<T>(T);
impl<T> std::ops::Deref for FileTimeHighFixture_184_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FileTimeHighFixture_184_SyncCell<T> {}
unsafe impl<T> Send for FileTimeHighFixture_184_SyncCell<T> {}

unsafe fn __static_init_FileTimeHighFixture_184() -> FileTimeHighFixture_184_SyncCell<u64> {
    FileTimeHighFixture_184_SyncCell(unsafe {  0_u64 
    })
}

/// The static, initialised exactly once.
pub static FileTimeHighFixture_184: std::sync::OnceLock<FileTimeHighFixture_184_SyncCell<u64>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FileTimeHighFixture_184_get() -> &'static u64 {
    &FileTimeHighFixture_184.get_or_init(|| unsafe { __static_init_FileTimeHighFixture_184() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FileTimeHighFixture_184_get_mut() -> &'static mut u64 {
    let cell = FileTimeHighFixture_184.get_or_init(|| unsafe { __static_init_FileTimeHighFixture_184() });
    &mut (*(cell as *const FileTimeHighFixture_184_SyncCell<u64> as *mut FileTimeHighFixture_184_SyncCell<u64>)).0
}
pub unsafe fn GetSystemTimeAsFileTime_130(mut ft: *mut FILETIME) {
    (*FileTimeCalls_182_get_mut()).postfix_inc();
    (*ft).dwLowDateTime = (*FileTimeLowFixture_183_get_mut());
    (*ft).dwHighDateTime =
        (*FileTimeHighFixture_184_get_mut());
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SMUDGE_POOL_SLOTS_185_SyncCell<T>(T);
impl<T> std::ops::Deref for SMUDGE_POOL_SLOTS_185_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SMUDGE_POOL_SLOTS_185_SyncCell<T> {}
unsafe impl<T> Send for SMUDGE_POOL_SLOTS_185_SyncCell<T> {}

unsafe fn __static_init_SMUDGE_POOL_SLOTS_185() -> SMUDGE_POOL_SLOTS_185_SyncCell<i32> {
    SMUDGE_POOL_SLOTS_185_SyncCell(unsafe {  32 
    })
}

/// The static, initialised exactly once.
pub static SMUDGE_POOL_SLOTS_185: std::sync::OnceLock<SMUDGE_POOL_SLOTS_185_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SMUDGE_POOL_SLOTS_185_get() -> &'static i32 {
    &SMUDGE_POOL_SLOTS_185.get_or_init(|| unsafe { __static_init_SMUDGE_POOL_SLOTS_185() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SMUDGE_POOL_SLOTS_185_get_mut() -> &'static mut i32 {
    let cell = SMUDGE_POOL_SLOTS_185.get_or_init(|| unsafe { __static_init_SMUDGE_POOL_SLOTS_185() });
    &mut (*(cell as *const SMUDGE_POOL_SLOTS_185_SyncCell<i32> as *mut SMUDGE_POOL_SLOTS_185_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SmudgeStorage_186_SyncCell<T>(T);
impl<T> std::ops::Deref for SmudgeStorage_186_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SmudgeStorage_186_SyncCell<T> {}
unsafe impl<T> Send for SmudgeStorage_186_SyncCell<T> {}

unsafe fn __static_init_SmudgeStorage_186() -> SmudgeStorage_186_SyncCell<[[u64; 128]; 32]> {
    SmudgeStorage_186_SyncCell(unsafe {  [[0_u64; 128]; 32] 
    })
}

/// The static, initialised exactly once.
pub static SmudgeStorage_186: std::sync::OnceLock<SmudgeStorage_186_SyncCell<[[u64; 128]; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SmudgeStorage_186_get() -> &'static [[u64; 128]; 32] {
    &SmudgeStorage_186.get_or_init(|| unsafe { __static_init_SmudgeStorage_186() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SmudgeStorage_186_get_mut() -> &'static mut [[u64; 128]; 32] {
    let cell = SmudgeStorage_186.get_or_init(|| unsafe { __static_init_SmudgeStorage_186() });
    &mut (*(cell as *const SmudgeStorage_186_SyncCell<[[u64; 128]; 32]> as *mut SmudgeStorage_186_SyncCell<[[u64; 128]; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SmudgeSlotUsed_187_SyncCell<T>(T);
impl<T> std::ops::Deref for SmudgeSlotUsed_187_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SmudgeSlotUsed_187_SyncCell<T> {}
unsafe impl<T> Send for SmudgeSlotUsed_187_SyncCell<T> {}

unsafe fn __static_init_SmudgeSlotUsed_187() -> SmudgeSlotUsed_187_SyncCell<[bool; 32]> {
    SmudgeSlotUsed_187_SyncCell(unsafe {  [false; 32] 
    })
}

/// The static, initialised exactly once.
pub static SmudgeSlotUsed_187: std::sync::OnceLock<SmudgeSlotUsed_187_SyncCell<[bool; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SmudgeSlotUsed_187_get() -> &'static [bool; 32] {
    &SmudgeSlotUsed_187.get_or_init(|| unsafe { __static_init_SmudgeSlotUsed_187() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SmudgeSlotUsed_187_get_mut() -> &'static mut [bool; 32] {
    let cell = SmudgeSlotUsed_187.get_or_init(|| unsafe { __static_init_SmudgeSlotUsed_187() });
    &mut (*(cell as *const SmudgeSlotUsed_187_SyncCell<[bool; 32]> as *mut SmudgeSlotUsed_187_SyncCell<[bool; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AllocateCalls_107_SyncCell<T>(T);
impl<T> std::ops::Deref for AllocateCalls_107_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AllocateCalls_107_SyncCell<T> {}
unsafe impl<T> Send for AllocateCalls_107_SyncCell<T> {}

unsafe fn __static_init_AllocateCalls_107() -> AllocateCalls_107_SyncCell<i32> {
    AllocateCalls_107_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static AllocateCalls_107: std::sync::OnceLock<AllocateCalls_107_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AllocateCalls_107_get() -> &'static i32 {
    &AllocateCalls_107.get_or_init(|| unsafe { __static_init_AllocateCalls_107() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AllocateCalls_107_get_mut() -> &'static mut i32 {
    let cell = AllocateCalls_107.get_or_init(|| unsafe { __static_init_AllocateCalls_107() });
    &mut (*(cell as *const AllocateCalls_107_SyncCell<i32> as *mut AllocateCalls_107_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FreeCalls_108_SyncCell<T>(T);
impl<T> std::ops::Deref for FreeCalls_108_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FreeCalls_108_SyncCell<T> {}
unsafe impl<T> Send for FreeCalls_108_SyncCell<T> {}

unsafe fn __static_init_FreeCalls_108() -> FreeCalls_108_SyncCell<i32> {
    FreeCalls_108_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static FreeCalls_108: std::sync::OnceLock<FreeCalls_108_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FreeCalls_108_get() -> &'static i32 {
    &FreeCalls_108.get_or_init(|| unsafe { __static_init_FreeCalls_108() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FreeCalls_108_get_mut() -> &'static mut i32 {
    let cell = FreeCalls_108.get_or_init(|| unsafe { __static_init_FreeCalls_108() });
    &mut (*(cell as *const FreeCalls_108_SyncCell<i32> as *mut FreeCalls_108_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CtorCalls_109_SyncCell<T>(T);
impl<T> std::ops::Deref for CtorCalls_109_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CtorCalls_109_SyncCell<T> {}
unsafe impl<T> Send for CtorCalls_109_SyncCell<T> {}

unsafe fn __static_init_CtorCalls_109() -> CtorCalls_109_SyncCell<i32> {
    CtorCalls_109_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static CtorCalls_109: std::sync::OnceLock<CtorCalls_109_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CtorCalls_109_get() -> &'static i32 {
    &CtorCalls_109.get_or_init(|| unsafe { __static_init_CtorCalls_109() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CtorCalls_109_get_mut() -> &'static mut i32 {
    let cell = CtorCalls_109.get_or_init(|| unsafe { __static_init_CtorCalls_109() });
    &mut (*(cell as *const CtorCalls_109_SyncCell<i32> as *mut CtorCalls_109_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastType_110_SyncCell<T>(T);
impl<T> std::ops::Deref for LastType_110_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastType_110_SyncCell<T> {}
unsafe impl<T> Send for LastType_110_SyncCell<T> {}

unsafe fn __static_init_LastType_110() -> LastType_110_SyncCell<SmudgeType> {
    LastType_110_SyncCell(unsafe {  SmudgeType_SMUDGE_NONE 
    })
}

/// The static, initialised exactly once.
pub static LastType_110: std::sync::OnceLock<LastType_110_SyncCell<SmudgeType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastType_110_get() -> &'static SmudgeType {
    &LastType_110.get_or_init(|| unsafe { __static_init_LastType_110() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastType_110_get_mut() -> &'static mut SmudgeType {
    let cell = LastType_110.get_or_init(|| unsafe { __static_init_LastType_110() });
    &mut (*(cell as *const LastType_110_SyncCell<SmudgeType> as *mut LastType_110_SyncCell<SmudgeType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastCoord_111_SyncCell<T>(T);
impl<T> std::ops::Deref for LastCoord_111_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastCoord_111_SyncCell<T> {}
unsafe impl<T> Send for LastCoord_111_SyncCell<T> {}

unsafe fn __static_init_LastCoord_111() -> LastCoord_111_SyncCell<u32> {
    LastCoord_111_SyncCell(unsafe {  0_u32 
    })
}

/// The static, initialised exactly once.
pub static LastCoord_111: std::sync::OnceLock<LastCoord_111_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastCoord_111_get() -> &'static u32 {
    &LastCoord_111.get_or_init(|| unsafe { __static_init_LastCoord_111() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastCoord_111_get_mut() -> &'static mut u32 {
    let cell = LastCoord_111.get_or_init(|| unsafe { __static_init_LastCoord_111() });
    &mut (*(cell as *const LastCoord_111_SyncCell<u32> as *mut LastCoord_111_SyncCell<u32>)).0
}

impl AnimTypeHeap {
    pub unsafe fn Ptr(this: *const Self, mut id: i32) -> CCPtr_AnimTypeClass_ {
        let mut idx: i32 = ((id) + (1));
        if ((idx) < (0)) || ((idx) >= (130)) {
            return ({
                let mut __v: CCPtr_AnimTypeClass_ = std::mem::zeroed();
                CCPtr_AnimTypeClass_::construct_2(&raw mut __v, std::ptr::null_mut());
                __v
            });
        }
        return ({
            let mut __v: CCPtr_AnimTypeClass_ = std::mem::zeroed();
            CCPtr_AnimTypeClass_::construct_2(
                &raw mut __v,
                (&mut (*AnimTypeSlots_145_get_mut())
                    [(idx) as usize] as *mut AnimTypeClass),
            );
            __v
        });
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AnimTypes_119_SyncCell<T>(T);
impl<T> std::ops::Deref for AnimTypes_119_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AnimTypes_119_SyncCell<T> {}
unsafe impl<T> Send for AnimTypes_119_SyncCell<T> {}

unsafe fn __static_init_AnimTypes_119() -> AnimTypes_119_SyncCell<AnimTypeHeap> {
    AnimTypes_119_SyncCell(unsafe {  <AnimTypeHeap>::default() 
    })
}

/// The static, initialised exactly once.
pub static AnimTypes_119: std::sync::OnceLock<AnimTypes_119_SyncCell<AnimTypeHeap>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AnimTypes_119_get() -> &'static AnimTypeHeap {
    &AnimTypes_119.get_or_init(|| unsafe { __static_init_AnimTypes_119() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AnimTypes_119_get_mut() -> &'static mut AnimTypeHeap {
    let cell = AnimTypes_119.get_or_init(|| unsafe { __static_init_AnimTypes_119() });
    &mut (*(cell as *const AnimTypes_119_SyncCell<AnimTypeHeap> as *mut AnimTypes_119_SyncCell<AnimTypeHeap>)).0
}

pub unsafe fn __cpp2rust_init_globals() {
    *PRECISION_20_get();
    *AdjacentCell_36_get();
    *AdjacentCoord_37_get();
    *Facing32Table_38_get();
    *Pixel2Lepton_65_get();
    *Frame_71_get();
    *GameActive_72_get();
    *ScenarioInit_73_get();
    *RandomPickCalls_51_get();
    *Rule_74_get();
    *Session_75_get();
    *PlayerPtr_76_get();
    *Map_84_get();
    *Logic_85_get();
    let _ = StubMapCells_79_get().len();
    *FadingShade_80_get();
    *UnitShadow_81_get();
    *TranslucentTable_82_get();
    *WhiteTranslucentTable_83_get();
    *BodyShape_88_get();
    *DrawShapeCalls_90_get();
    *DrawShapeLastX_91_get();
    *DrawShapeLastY_92_get();
    *DrawShapeLastNum_93_get();
    *DrawShapeLastWindow_94_get();
    *DrawShapeLastFlags_95_get();
    *DrawShapeLastShape_96_get();
    *DrawShapeLastFading_97_get();
    *DrawShapeLastGhost_98_get();
    *DrawShapeLastObj_99_get();
    *ExplosionCalls_100_get();
    *ExplosionLastCoord_101_get();
    *ExplosionLastStrength_102_get();
    *ExplosionLastWarhead_103_get();
    *ExplosionLastSource_104_get();
    *GlyphXPrintCalls_105_get();
    *ShortenCalls_137_get();
    *ExplosionVictim_138_get();
    *CombatAnimFixture_139_get();
    *ANIM_POOL_SLOTS_140_get();
    *AnimStorage_141_get();
    *AnimSlotUsed_142_get();
    *BulletTypeSlots_144_get();
    *AnimTypeSlots_145_get();
    *OverlayTypeSlots_146_get();
    *FixtureRegistry_147_get();
    *FixtureRegistryCount_148_get();
    *Anims_106_get();
    *GameSpeed_113_get();
    *IsTheaterShape_112_get();
    *Options_117_get();
    *ColorRemaps_118_get();
    *HousePointerFixture_163_get();
    *SoundEffectCalls_164_get();
    *SoundLastSound_165_get();
    *SoundLastCoord_166_get();
    *PercentChanceCalls_167_get();
    *PercentChanceLast_168_get();
    *PercentChanceFixture_169_get();
    *ShakeScreenCalls_170_get();
    *ShakeScreenLast_171_get();
    *WideAreaCalls_172_get();
    *WideAreaLastCoord_173_get();
    *WideAreaLastRadius_174_get();
    *WideAreaLastDamage_175_get();
    *WideAreaLastSource_176_get();
    *WideAreaLastWarhead_177_get();
    *BuildFrameCountCalls_178_get();
    *BuildFrameCountFixture_179_get();
    *BuildFrameHeightCalls_180_get();
    *BuildFrameHeightFixture_181_get();
    *FileTimeCalls_182_get();
    *FileTimeLowFixture_183_get();
    *FileTimeHighFixture_184_get();
    *SMUDGE_POOL_SLOTS_185_get();
    *SmudgeStorage_186_get();
    *SmudgeSlotUsed_187_get();
    *AllocateCalls_107_get();
    *FreeCalls_108_get();
    *CtorCalls_109_get();
    *LastType_110_get();
    *LastCoord_111_get();
    *AnimTypes_119_get();
}
