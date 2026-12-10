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
    Raw: u32,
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
pub struct CCPtr_BulletTypeClass_ {
    pub Ptr: *mut BulletTypeClass,
}
impl CCPtr_BulletTypeClass_ {
pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Ptr).write(std::ptr::null_mut());
    }
pub unsafe fn operator_deref(this: *const Self) -> *mut BulletTypeClass {
        return &mut (*(*this).Ptr);
    }
pub unsafe fn operator_arrow(this: *const Self) -> *mut BulletTypeClass {
        return ((*this).Ptr);
    }
pub unsafe fn operator_assign_10(
        this: *mut Self,
        mut ptr: *mut BulletTypeClass,
    ) -> *mut CCPtr_BulletTypeClass_ {
        (*this).Ptr = ptr;
        return &mut (*this);
    }
pub unsafe fn construct_2(this: *mut Self, mut ptr: *mut BulletTypeClass) {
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
pub unsafe fn XY_Cell_27(mut x: i32, mut y: i32) -> i16 {
    return ((((x as u32) & (127_u32)) | (((y as u32) & (127_u32)) << (7))) as i16);
}
pub unsafe fn Cell_Coord_28(mut cell: i16) -> u32 {
    let mut cx: u32 = ((unsafe { Cell_X_24(cell) }) as u32);
    let mut cy: u32 = ((unsafe { Cell_Y_25(cell) }) as u32);
    return ((((cx) << (8)) | (((256) / (2)) as u32))
        | ((((cy) << (8)) | (((256) / (2)) as u32)) << (16)));
}
pub unsafe fn Lepton_To_Pixel_29(mut lepton: u16) -> i32 {
    return ((((((lepton as i16) as i32) * (24)) + ((256) / (2)))
        - (if ((lepton as i32) < (0)) {
            ((256) - (1))
        } else {
            0
        }))
        / (256));
}
pub unsafe fn Coord_Snap_30(mut coord: u32) -> u32 {
    return (((coord) & (4278255360_u32))
        | ((((256) / (2)) as u32) | ((((256) / (2)) as u32) << (16))));
}
pub unsafe fn Coord_Fraction_31(mut coord: u32) -> u32 {
    return ((coord) & (16711935_u32));
}
pub unsafe fn Coord_Add_32(mut coord1: u32, mut coord2: u32) -> u32 {
    let mut x: u32 = ((((((unsafe { Coord_X_22(coord1) }) as i16) as i32)
        + (((unsafe { Coord_X_22(coord2) }) as i16) as i32)) as u16) as u32);
    let mut y: u32 = ((((((unsafe { Coord_Y_23(coord1) }) as i16) as i32)
        + (((unsafe { Coord_Y_23(coord2) }) as i16) as i32)) as u16) as u32);
    return (((x) | ((y) << (16))) as u32);
}
pub unsafe fn Coord_Sub_33(mut coord1: u32, mut coord2: u32) -> u32 {
    let mut x: u32 = ((((((unsafe { Coord_X_22(coord1) }) as i16) as i32)
        - (((unsafe { Coord_X_22(coord2) }) as i16) as i32)) as u16) as u32);
    let mut y: u32 = ((((((unsafe { Coord_Y_23(coord1) }) as i16) as i32)
        - (((unsafe { Coord_Y_23(coord2) }) as i16) as i32)) as u16) as u32);
    return (((x) | ((y) << (16))) as u32);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AdjacentCell_34_SyncCell<T>(T);
impl<T> std::ops::Deref for AdjacentCell_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AdjacentCell_34_SyncCell<T> {}
unsafe impl<T> Send for AdjacentCell_34_SyncCell<T> {}

unsafe fn __static_init_AdjacentCell_34() -> AdjacentCell_34_SyncCell<[i16; 8]> {
    AdjacentCell_34_SyncCell(unsafe { 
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
pub static AdjacentCell_34: std::sync::OnceLock<AdjacentCell_34_SyncCell<[i16; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AdjacentCell_34_get() -> &'static [i16; 8] {
    &AdjacentCell_34.get_or_init(|| unsafe { __static_init_AdjacentCell_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AdjacentCell_34_get_mut() -> &'static mut [i16; 8] {
    let cell = AdjacentCell_34.get_or_init(|| unsafe { __static_init_AdjacentCell_34() });
    &mut (*(cell as *const AdjacentCell_34_SyncCell<[i16; 8]> as *mut AdjacentCell_34_SyncCell<[i16; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AdjacentCoord_35_SyncCell<T>(T);
impl<T> std::ops::Deref for AdjacentCoord_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AdjacentCoord_35_SyncCell<T> {}
unsafe impl<T> Send for AdjacentCoord_35_SyncCell<T> {}

unsafe fn __static_init_AdjacentCoord_35() -> AdjacentCoord_35_SyncCell<[u32; 8]> {
    AdjacentCoord_35_SyncCell(unsafe { 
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
pub static AdjacentCoord_35: std::sync::OnceLock<AdjacentCoord_35_SyncCell<[u32; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AdjacentCoord_35_get() -> &'static [u32; 8] {
    &AdjacentCoord_35.get_or_init(|| unsafe { __static_init_AdjacentCoord_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AdjacentCoord_35_get_mut() -> &'static mut [u32; 8] {
    let cell = AdjacentCoord_35.get_or_init(|| unsafe { __static_init_AdjacentCoord_35() });
    &mut (*(cell as *const AdjacentCoord_35_SyncCell<[u32; 8]> as *mut AdjacentCoord_35_SyncCell<[u32; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Facing32Table_36_SyncCell<T>(T);
impl<T> std::ops::Deref for Facing32Table_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Facing32Table_36_SyncCell<T> {}
unsafe impl<T> Send for Facing32Table_36_SyncCell<T> {}

unsafe fn __static_init_Facing32Table_36() -> Facing32Table_36_SyncCell<[u8; 256]> {
    Facing32Table_36_SyncCell(unsafe { 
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
pub static Facing32Table_36: std::sync::OnceLock<Facing32Table_36_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Facing32Table_36_get() -> &'static [u8; 256] {
    &Facing32Table_36.get_or_init(|| unsafe { __static_init_Facing32Table_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Facing32Table_36_get_mut() -> &'static mut [u8; 256] {
    let cell = Facing32Table_36.get_or_init(|| unsafe { __static_init_Facing32Table_36() });
    &mut (*(cell as *const Facing32Table_36_SyncCell<[u8; 256]> as *mut Facing32Table_36_SyncCell<[u8; 256]>)).0
}
pub unsafe fn Dir_To_32_37(mut facing: u8) -> i32 {
    return ((*Facing32Table_36_get_mut())[(facing) as usize]
        as i32);
}
pub unsafe fn Dir_Facing_38(mut dir: u8) -> i32 {
    return (((dir as i32) >> (5)) & (7));
}
pub unsafe fn Desired_Facing8_39(mut x1: i32, mut y1: i32, mut x2: i32, mut y2: i32) -> u8 {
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
pub unsafe fn Desired_Facing256_40(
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
pub unsafe fn Direction256_41(mut coord1: u32, mut coord2: u32) -> u8 {
    return (unsafe {
        let _srcx: i32 = ((unsafe { Coord_X_22(coord1) }) as i32);
        let _srcy: i32 = ((unsafe { Coord_Y_23(coord1) }) as i32);
        let _dstx: i32 = ((unsafe { Coord_X_22(coord2) }) as i32);
        let _dsty: i32 = ((unsafe { Coord_Y_23(coord2) }) as i32);
        Desired_Facing256_40(_srcx, _srcy, _dstx, _dsty)
    });
}
pub unsafe fn Direction_42(mut coord1: u32, mut coord2: u32) -> u8 {
    return (unsafe {
        let _srcx: i32 = ((unsafe { Coord_X_22(coord1) }) as i32);
        let _srcy: i32 = ((unsafe { Coord_Y_23(coord1) }) as i32);
        let _dstx: i32 = ((unsafe { Coord_X_22(coord2) }) as i32);
        let _dsty: i32 = ((unsafe { Coord_Y_23(coord2) }) as i32);
        Desired_Facing256_40(_srcx, _srcy, _dstx, _dsty)
    });
}
pub unsafe fn Direction_43(mut cell1: i16, mut cell2: i16) -> u8 {
    return (unsafe {
        let _x1: i32 = (unsafe { Cell_X_24(cell1) });
        let _y1: i32 = (unsafe { Cell_Y_25(cell1) });
        let _x2: i32 = (unsafe { Cell_X_24(cell2) });
        let _y2: i32 = (unsafe { Cell_Y_25(cell2) });
        Desired_Facing8_39(_x1, _y1, _x2, _y2)
    });
}
pub unsafe fn Adjacent_Cell_44(mut coord: u32, mut dir: FacingType) -> u32 {
    return (unsafe {
        Coord_Snap_30(
            (unsafe {
                Coord_Add_32(
                    (*AdjacentCoord_35_get_mut())
                        [((dir as i32) & (7)) as usize],
                    coord,
                )
            }),
        )
    });
}
pub unsafe fn Adjacent_Cell_45(mut coord: u32, mut dir: u8) -> u32 {
    return (unsafe { Adjacent_Cell_44(coord, ((unsafe { Dir_Facing_38(dir) }) as FacingType)) });
}
pub unsafe fn Adjacent_Cell_46(mut cell: i16, mut dir: FacingType) -> i16 {
    return (((cell as i32)
        + ((*AdjacentCell_34_get_mut())[(dir) as usize]
            as i32)) as i16);
}
pub unsafe fn Coord_Cell_47(mut coord: u32) -> i16 {
    let mut cx: u32 = (((coord) >> (8)) & (255_u32));
    let mut cy: u32 = (((coord) >> (24)) & (255_u32));
    return ((((cx) & (127_u32)) | (((cy) & (127_u32)) << (7))) as i16);
}
pub unsafe fn Distance_48(mut coord1: u32, mut coord2: u32) -> i32 {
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
pub unsafe fn Random_Pick_50(mut low: i32, mut high: i32) -> i32 {
    (*RandomPickCalls_49_get_mut()).postfix_inc();
    return (low);
}
pub unsafe fn calcx_51(mut param1: i16, mut distance: i16) -> i32 {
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
pub unsafe fn calcy_52(mut param1: i16, mut distance: i16) -> i32 {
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
pub unsafe fn Move_Point_53(mut x: *mut i16, mut y: *mut i16, mut dir: u8, mut distance: u16) {
    distance = distance;
    {
        let mut __tmp_1 = (unsafe {
            calcx_51(
                ((*(*_cos_table_56_get_mut())
                    .offset((dir) as isize)) as i16),
                (distance as i16),
            )
        });
        (*x) = (((*x) as i32) + __tmp_1) as i16
    };
    {
        let mut __tmp_2 = (unsafe {
            calcy_52(
                ((*(*_sin_table_57_get_mut())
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
struct CosTable_54_SyncCell<T>(T);
impl<T> std::ops::Deref for CosTable_54_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CosTable_54_SyncCell<T> {}
unsafe impl<T> Send for CosTable_54_SyncCell<T> {}

unsafe fn __static_init_CosTable_54() -> CosTable_54_SyncCell<[u8; 256]> {
    CosTable_54_SyncCell(unsafe { 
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
pub static CosTable_54: std::sync::OnceLock<CosTable_54_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CosTable_54_get() -> &'static [u8; 256] {
    &CosTable_54.get_or_init(|| unsafe { __static_init_CosTable_54() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CosTable_54_get_mut() -> &'static mut [u8; 256] {
    let cell = CosTable_54.get_or_init(|| unsafe { __static_init_CosTable_54() });
    &mut (*(cell as *const CosTable_54_SyncCell<[u8; 256]> as *mut CosTable_54_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SinTable_55_SyncCell<T>(T);
impl<T> std::ops::Deref for SinTable_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SinTable_55_SyncCell<T> {}
unsafe impl<T> Send for SinTable_55_SyncCell<T> {}

unsafe fn __static_init_SinTable_55() -> SinTable_55_SyncCell<[u8; 256]> {
    SinTable_55_SyncCell(unsafe { 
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
pub static SinTable_55: std::sync::OnceLock<SinTable_55_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SinTable_55_get() -> &'static [u8; 256] {
    &SinTable_55.get_or_init(|| unsafe { __static_init_SinTable_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SinTable_55_get_mut() -> &'static mut [u8; 256] {
    let cell = SinTable_55.get_or_init(|| unsafe { __static_init_SinTable_55() });
    &mut (*(cell as *const SinTable_55_SyncCell<[u8; 256]> as *mut SinTable_55_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _cos_table_56_SyncCell<T>(T);
impl<T> std::ops::Deref for _cos_table_56_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _cos_table_56_SyncCell<T> {}
unsafe impl<T> Send for _cos_table_56_SyncCell<T> {}

unsafe fn __static_init__cos_table_56() -> _cos_table_56_SyncCell<*const c_char> {
    _cos_table_56_SyncCell(unsafe { 
        ((&(*CosTable_54_get_mut())[(0) as usize] as *const u8)
            as *const u8 as *mut c_char)
            .cast_const()
    
    })
}

/// The static, initialised exactly once.
pub static _cos_table_56: std::sync::OnceLock<_cos_table_56_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _cos_table_56_get() -> &'static *const c_char {
    &_cos_table_56.get_or_init(|| unsafe { __static_init__cos_table_56() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _cos_table_56_get_mut() -> &'static mut *const c_char {
    let cell = _cos_table_56.get_or_init(|| unsafe { __static_init__cos_table_56() });
    &mut (*(cell as *const _cos_table_56_SyncCell<*const c_char> as *mut _cos_table_56_SyncCell<*const c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _sin_table_57_SyncCell<T>(T);
impl<T> std::ops::Deref for _sin_table_57_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _sin_table_57_SyncCell<T> {}
unsafe impl<T> Send for _sin_table_57_SyncCell<T> {}

unsafe fn __static_init__sin_table_57() -> _sin_table_57_SyncCell<*const c_char> {
    _sin_table_57_SyncCell(unsafe { 
        ((&(*SinTable_55_get_mut())[(0) as usize] as *const u8)
            as *const u8 as *mut c_char)
            .cast_const()
    
    })
}

/// The static, initialised exactly once.
pub static _sin_table_57: std::sync::OnceLock<_sin_table_57_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _sin_table_57_get() -> &'static *const c_char {
    &_sin_table_57.get_or_init(|| unsafe { __static_init__sin_table_57() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _sin_table_57_get_mut() -> &'static mut *const c_char {
    let cell = _sin_table_57.get_or_init(|| unsafe { __static_init__sin_table_57() });
    &mut (*(cell as *const _sin_table_57_SyncCell<*const c_char> as *mut _sin_table_57_SyncCell<*const c_char>)).0
}
pub unsafe fn Coord_Move_58(mut start: u32, mut dir: u8, mut distance: u16) -> u32 {
    (unsafe {
        let _x: *mut i16 = &mut (*((&mut start as *mut u32) as *mut i16));
        let _y: *mut i16 = &mut (*(((&mut start as *mut u32) as *mut i16).offset((1) as isize)));
        Move_Point_53(_x, _y, dir, distance)
    });
    return (start);
}
pub unsafe fn Coord_Scatter_59(mut coord: u32, mut distance: u32, mut lock: bool) -> u32 {
    let mut newcoord: u32 = 0_u32;
    newcoord = (unsafe {
        Coord_Move_58(
            coord,
            ((unsafe { Random_Pick_50((anon_16_DIR_N as i32), (anon_16_DIR_MAX as i32)) }) as u8),
            (distance as u16),
        )
    });
    if (((newcoord) & (2147516416_u32)) != 0) {
        newcoord = coord;
    }
    if lock {
        newcoord = (unsafe { Coord_Snap_30(newcoord) });
    }
    return (newcoord);
}
pub unsafe fn Coord_XLepton_60(mut coord: u32) -> u16 {
    return (((coord) & (255_u32)) as u16);
}
pub unsafe fn Coord_YLepton_61(mut coord: u32) -> u16 {
    return ((((coord) >> (16)) & (255_u32)) as u16);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Pixel2Lepton_62_SyncCell<T>(T);
impl<T> std::ops::Deref for Pixel2Lepton_62_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Pixel2Lepton_62_SyncCell<T> {}
unsafe impl<T> Send for Pixel2Lepton_62_SyncCell<T> {}

unsafe fn __static_init_Pixel2Lepton_62() -> Pixel2Lepton_62_SyncCell<[u8; 24]> {
    Pixel2Lepton_62_SyncCell(unsafe { 
        [
            0_u8, 11_u8, 21_u8, 32_u8, 43_u8, 53_u8, 64_u8, 75_u8, 85_u8, 96_u8, 107_u8, 117_u8,
            128_u8, 139_u8, 149_u8, 160_u8, 171_u8, 181_u8, 192_u8, 203_u8, 213_u8, 224_u8, 235_u8,
            245_u8,
        ]
    
    })
}

/// The static, initialised exactly once.
pub static Pixel2Lepton_62: std::sync::OnceLock<Pixel2Lepton_62_SyncCell<[u8; 24]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Pixel2Lepton_62_get() -> &'static [u8; 24] {
    &Pixel2Lepton_62.get_or_init(|| unsafe { __static_init_Pixel2Lepton_62() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Pixel2Lepton_62_get_mut() -> &'static mut [u8; 24] {
    let cell = Pixel2Lepton_62.get_or_init(|| unsafe { __static_init_Pixel2Lepton_62() });
    &mut (*(cell as *const Pixel2Lepton_62_SyncCell<[u8; 24]> as *mut Pixel2Lepton_62_SyncCell<[u8; 24]>)).0
}
pub unsafe fn Coord_Spillage_List_63(mut coord: u32, mut maxsize: i32) -> *const i16 {
    let mut index: i32 = 0;
    let mut x: i32 = 0_i32;
    let mut y: i32 = 0_i32;
    if ((maxsize) > ((24) * (2))) {
        return (&(*_gigundo_67_get_mut())[(0) as usize]
            as *const i16);
    }
    if ((maxsize) > (24)) {
        maxsize = ((unsafe { min_17(maxsize, ((24) * (2))) }) / (2));
        x = (((24) * ((unsafe { Coord_XLepton_60(coord) }) as i32)) / (256));
        y = (((24) * ((unsafe { Coord_YLepton_61(coord) }) as i32)) / (256));
        let mut left: i32 = ((x) - (maxsize));
        let mut right: i32 = ((x) + (maxsize));
        let mut top: i32 = ((y) - (maxsize));
        let mut bottom: i32 = ((y) + (maxsize));
        (*_manual_65_get_mut())
            [(index.postfix_inc()) as usize] = 0_i16;
        if ((left) < (0)) {
            (*_manual_65_get_mut())
                [(index.postfix_inc()) as usize] = (-1_i32 as i16);
        }
        if ((right) >= (24)) {
            (*_manual_65_get_mut())
                [(index.postfix_inc()) as usize] = 1_i16;
        }
        if ((top) < (0)) {
            (*_manual_65_get_mut())
                [(index.postfix_inc()) as usize] = (-128_i32 as i16);
        }
        if ((bottom) >= (24)) {
            (*_manual_65_get_mut())
                [(index.postfix_inc()) as usize] = 128_i16;
        }
        if ((left) < (0)) && ((top) < (0)) {
            (*_manual_65_get_mut())
                [(index.postfix_inc()) as usize] = (-((128) + (1)) as i16);
        }
        if ((right) >= (24)) && ((bottom) >= (24)) {
            (*_manual_65_get_mut())
                [(index.postfix_inc()) as usize] = (((128) + (1)) as i16);
        }
        if ((left) < (0)) && ((bottom) >= (24)) {
            (*_manual_65_get_mut())
                [(index.postfix_inc()) as usize] = (((128) - (1)) as i16);
        }
        if ((right) >= (24)) && ((top) < (0)) {
            (*_manual_65_get_mut())
                [(index.postfix_inc()) as usize] = (-((128) - (1)) as i16);
        }
        (*_manual_65_get_mut())[(index) as usize] = 32767_i16;
        return (&mut (*_manual_65_get_mut())[(0) as usize]
            as *mut i16)
            .cast_const();
    }
    let mut posval: i32 = ((*Pixel2Lepton_62_get_mut())
        [(((24) - (maxsize)) / (2)) as usize] as i32);
    x = (((unsafe { Coord_XLepton_60(coord) }) as i32) - (128));
    y = (((unsafe { Coord_YLepton_61(coord) }) as i32) - (128));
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
    return (&(*_MoveSpillage_64_get_mut())
        [((*_SpillTable_66_get_mut())[(index) as usize])
            as usize][(0) as usize] as *const i16);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _MoveSpillage_64_SyncCell<T>(T);
impl<T> std::ops::Deref for _MoveSpillage_64_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _MoveSpillage_64_SyncCell<T> {}
unsafe impl<T> Send for _MoveSpillage_64_SyncCell<T> {}

unsafe fn __static_init__MoveSpillage_64() -> _MoveSpillage_64_SyncCell<[[i16; 5]; 9]> {
    _MoveSpillage_64_SyncCell(unsafe { 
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
pub static _MoveSpillage_64: std::sync::OnceLock<_MoveSpillage_64_SyncCell<[[i16; 5]; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _MoveSpillage_64_get() -> &'static [[i16; 5]; 9] {
    &_MoveSpillage_64.get_or_init(|| unsafe { __static_init__MoveSpillage_64() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _MoveSpillage_64_get_mut() -> &'static mut [[i16; 5]; 9] {
    let cell = _MoveSpillage_64.get_or_init(|| unsafe { __static_init__MoveSpillage_64() });
    &mut (*(cell as *const _MoveSpillage_64_SyncCell<[[i16; 5]; 9]> as *mut _MoveSpillage_64_SyncCell<[[i16; 5]; 9]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _manual_65_SyncCell<T>(T);
impl<T> std::ops::Deref for _manual_65_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _manual_65_SyncCell<T> {}
unsafe impl<T> Send for _manual_65_SyncCell<T> {}

unsafe fn __static_init__manual_65() -> _manual_65_SyncCell<[i16; 10]> {
    _manual_65_SyncCell(unsafe {  [0_i16; 10] 
    })
}

/// The static, initialised exactly once.
pub static _manual_65: std::sync::OnceLock<_manual_65_SyncCell<[i16; 10]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _manual_65_get() -> &'static [i16; 10] {
    &_manual_65.get_or_init(|| unsafe { __static_init__manual_65() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _manual_65_get_mut() -> &'static mut [i16; 10] {
    let cell = _manual_65.get_or_init(|| unsafe { __static_init__manual_65() });
    &mut (*(cell as *const _manual_65_SyncCell<[i16; 10]> as *mut _manual_65_SyncCell<[i16; 10]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _SpillTable_66_SyncCell<T>(T);
impl<T> std::ops::Deref for _SpillTable_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _SpillTable_66_SyncCell<T> {}
unsafe impl<T> Send for _SpillTable_66_SyncCell<T> {}

unsafe fn __static_init__SpillTable_66() -> _SpillTable_66_SyncCell<[i8; 16]> {
    _SpillTable_66_SyncCell(unsafe { 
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
pub static _SpillTable_66: std::sync::OnceLock<_SpillTable_66_SyncCell<[i8; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _SpillTable_66_get() -> &'static [i8; 16] {
    &_SpillTable_66.get_or_init(|| unsafe { __static_init__SpillTable_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _SpillTable_66_get_mut() -> &'static mut [i8; 16] {
    let cell = _SpillTable_66.get_or_init(|| unsafe { __static_init__SpillTable_66() });
    &mut (*(cell as *const _SpillTable_66_SyncCell<[i8; 16]> as *mut _SpillTable_66_SyncCell<[i8; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _gigundo_67_SyncCell<T>(T);
impl<T> std::ops::Deref for _gigundo_67_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _gigundo_67_SyncCell<T> {}
unsafe impl<T> Send for _gigundo_67_SyncCell<T> {}

unsafe fn __static_init__gigundo_67() -> _gigundo_67_SyncCell<[i16; 26]> {
    _gigundo_67_SyncCell(unsafe { 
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
pub static _gigundo_67: std::sync::OnceLock<_gigundo_67_SyncCell<[i16; 26]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _gigundo_67_get() -> &'static [i16; 26] {
    &_gigundo_67.get_or_init(|| unsafe { __static_init__gigundo_67() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _gigundo_67_get_mut() -> &'static mut [i16; 26] {
    let cell = _gigundo_67.get_or_init(|| unsafe { __static_init__gigundo_67() });
    &mut (*(cell as *const _gigundo_67_SyncCell<[i16; 26]> as *mut _gigundo_67_SyncCell<[i16; 26]>)).0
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
pub unsafe fn Distance_74(mut target1: i32, mut target2: i32) -> i32 {
    return (unsafe {
        let _coord1: u32 = (unsafe { As_Coord_75(target1) });
        let _coord2: u32 = (unsafe { As_Coord_75(target2) });
        Distance_48(_coord1, _coord2)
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
    pub ID: i32,
    pub RTTI: RTTIType,
    pub GraphicName: [c_char; 16],
    pub IsFootprint: u32,
    pub IsSentient: u32,
    pub ImageData: *const c_void,
    pub FixupCoord: u32,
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
        ObjectTypeClass::construct_1(this as *mut ObjectTypeClass, x);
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
    pub Type: AnimType,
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
        return &mut ((*AnimTypeSlots_131_get_mut())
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
            return (((unsafe { Dir_To_32_37((*this).CurrentFacing) })
                != (unsafe { Dir_To_32_37(oldfacing) })) as i32);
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
    pub ClosestResult: u32,
    pub ClosestCalls: i32,
    pub PlaceDownCalls: i32,
    pub PickUpCalls: i32,
    pub OverlapUpCalls: i32,
    pub OverlapDownCalls: i32,
}
impl MapClass {
    pub unsafe fn operator_index_2(this: *mut Self, mut coord: u32) -> *mut CellClass {
        return &mut ((*StubMapCells_76_get_mut())
            [((((unsafe { Coord_Cell_47(coord) }) as u16) as i32) & (16383)) as usize]);
    }
    pub unsafe fn operator_index_3(this: *const Self, mut coord: u32) -> *const CellClass {
        return &((*StubMapCells_76_get_mut())
            [((((unsafe { Coord_Cell_47(coord) }) as u16) as i32) & (16383)) as usize]);
    }
    pub unsafe fn operator_index_4(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return &mut ((*StubMapCells_76_get_mut())
            [(((cell as u16) as i32) & (16383)) as usize]);
    }
    pub unsafe fn operator_index_5(this: *const Self, mut cell: i16) -> *const CellClass {
        return &((*StubMapCells_76_get_mut())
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
            Direction_42(
                (unsafe { AbstractClass::Center_Coord(this as *mut AbstractClass) }),
                (unsafe { AbstractClass::Target_Coord(&raw const (*object)) }),
            )
        });
    }
pub unsafe fn Direction_11(this: *const Self, mut coord: u32) -> u8 {
        return (unsafe { Direction_42((unsafe { AbstractClass::Center_Coord(this as *mut AbstractClass) }), coord) });
    }
pub unsafe fn Direction_12(this: *const Self, mut target: i32) -> u8 {
        return (unsafe {
            Direction_42(
                (unsafe { AbstractClass::Center_Coord(this as *mut AbstractClass) }),
                (unsafe { As_Coord_75(target) }),
            )
        });
    }
pub unsafe fn Direction_13(this: *const Self, mut cell: i16) -> u8 {
        return (unsafe {
            Direction_43(
                (unsafe { Coord_Cell_47((unsafe { AbstractClass::Center_Coord(this as *mut AbstractClass) })) }),
                cell,
            )
        });
    }
pub unsafe fn Distance_15(this: *const Self, mut coord: u32) -> i32 {
        return (unsafe { Distance_48((unsafe { AbstractClass::Center_Coord(this as *mut AbstractClass) }), coord) });
    }
pub unsafe fn Distance_16(this: *const Self, mut object: *const AbstractClass) -> i32 {
        return (unsafe {
            Distance_48(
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
        let mut obj: *mut BuildingClass = (unsafe { As_Building_86(target, true) });
        let mut dist: i32 =
            (unsafe { AbstractClass::Distance_15(this as *mut AbstractClass, (unsafe { As_Coord_75(target) })) });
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
pub type anon_83 = u32;
pub const anon_83_FLIGHT_LEVEL: anon_83 = 256;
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
            < ((anon_83_FLIGHT_LEVEL as i32) - ((anon_83_FLIGHT_LEVEL as i32) / (3))))
        {
            return (LayerType_LAYER_GROUND);
        }
        return (LayerType_LAYER_TOP);
    }
pub unsafe fn Target_Coord(this: *const Self) -> u32 {
        return (unsafe {
            let _coord1: u32 = (unsafe { XY_Coord_26(0_u16, ((-(*this).Height as i16) as u16)) });
            let _coord2: u32 = (unsafe { ObjectClass::Center_Coord(this as *mut ObjectClass) });
            Coord_Add_32(_coord1, _coord2)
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
        if (*GameActive_69_get_mut())
            && (!((*this).IsInLimbo != 0))
        {
            (unsafe { ObjectClass::Unselect_All_Players(this as *mut ObjectClass) });
            (unsafe { ObjectClass::Detach_All(this as *mut ObjectClass, true) });
            (unsafe { ObjectClass::Mark(this as *mut ObjectClass, MarkType_MARK_UP) });
            (unsafe {
                let _object: *const ObjectClass = (this).cast_const();
                let _layer: LayerType =
                    (unsafe { ObjectClass::In_Which_Layer((this).cast_const()) });
                DisplayClass::Remove(&raw mut (*(Map_81_get_mut() as *mut MapClass as *mut DisplayClass)),
                    _object,
                    _layer,
                )
            });
            if ((*(unsafe { ObjectClass::Class_Of((this).cast_const()) })).IsSentient != 0) {
                (unsafe {
                    LogicStub::Delete(
                        &raw mut (*Logic_82_get_mut()),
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
        if ((*GameActive_69_get_mut())
            && ((*this).IsInLimbo != 0))
            && (!((*this).IsDown != 0))
        {
            if ((*ScenarioInit_70_get_mut()) != 0)
                || (((unsafe {
                    ObjectClass::Can_Enter_Cell(
                        (this).cast_const(),
                        (unsafe { Coord_Cell_47(coord) }),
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
                                DisplayClass::Submit(&raw mut (*(Map_81_get_mut() as *mut MapClass as *mut DisplayClass)),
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
                                    &raw mut (*Logic_82_get_mut()),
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
            if (unsafe { DisplayClass::Coord_To_Pixel(&raw mut (*(Map_81_get_mut() as *mut MapClass as *mut DisplayClass)),
                    coord,
                    &mut x,
                    &mut y,
                )
            }) {
                (unsafe { ObjectClass::Draw_It(this as *mut ObjectClass, x, y, WindowNumberType_WINDOW_TACTICAL) });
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
                (unsafe { Shorten_Attached_Anims_84(this) });
            }
            if ((*this).IsAnimAttached != 0) {
                (*this).Riser -= 1;
                (*this).Riser = (unsafe { max_18((*this).Riser, -3_i32) });
            } else {
                (*this).Riser -= (*Rule_71_get_mut()).Gravity;
                (*this).Riser = (unsafe { max_18((*this).Riser, -100_i32) });
            }
            if ((layer as i32)
                != ((unsafe { ObjectClass::In_Which_Layer((this).cast_const()) }) as i32))
            {
                (unsafe {
                    DisplayClass::Remove(&raw mut (*(Map_81_get_mut() as *mut MapClass as *mut DisplayClass)),
                        (this).cast_const(),
                        layer,
                    )
                });
                (unsafe {
                    let _object: *const ObjectClass = (this).cast_const();
                    let _layer: LayerType =
                        (unsafe { ObjectClass::In_Which_Layer((this).cast_const()) });
                    DisplayClass::Submit(&raw mut (*(Map_81_get_mut() as *mut MapClass as *mut DisplayClass)),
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
                                Coord_Cell_47(
                                    (unsafe { ObjectClass::Center_Coord((this).cast_const()) }),
                                )
                            });
                            let _object: *mut ObjectClass = this;
                            MapClass::Place_Down(
                                &raw mut (*Map_81_get_mut()),
                                _cell,
                                _object,
                            )
                        });
                    } else {
                        (unsafe {
                            let _cell: i16 = (unsafe {
                                Coord_Cell_47(
                                    (unsafe { ObjectClass::Center_Coord((this).cast_const()) }),
                                )
                            });
                            let _object: *mut ObjectClass = this;
                            MapClass::Pick_Up(
                                &raw mut (*Map_81_get_mut()),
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
                            let _cell: i16 = (unsafe { Coord_Cell_47((*this).Coord) });
                            let _object: *mut ObjectClass = this;
                            MapClass::Overlap_Up(
                                &raw mut (*Map_81_get_mut()),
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
                            let _cell: i16 = (unsafe { Coord_Cell_47((*this).Coord) });
                            let _object: *mut ObjectClass = this;
                            MapClass::Overlap_Down(
                                &raw mut (*Map_81_get_mut()),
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
                cell = (unsafe { Coord_Cell_47((*this).Coord) });
            } else {
                tech = std::ptr::null_mut();
            }
            if ((mark as i32) == (MarkType_MARK_DOWN as i32)) && (!((*this).IsDown != 0)) {
                if ((!(tech).is_null())
                    && (((*Session_72_get_mut()).Type as i32)
                        == (GameEnum_GAME_NORMAL as i32)))
                    && (((unsafe { ObjectClass::In_Which_Layer((this).cast_const()) }) as i32)
                        == (LayerType_LAYER_GROUND as i32))
                {
                    (unsafe {
                        CellClass::Adjust_Threat(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_4(
                                    &raw mut (*Map_81_get_mut()),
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
                    && (((*Session_72_get_mut()).Type as i32)
                        == (GameEnum_GAME_NORMAL as i32)))
                    && (((unsafe { ObjectClass::In_Which_Layer((this).cast_const()) }) as i32)
                        == (LayerType_LAYER_GROUND as i32))
                {
                    (unsafe {
                        CellClass::Adjust_Threat(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_4(
                                    &raw mut (*Map_81_get_mut()),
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
                        let _cell: i16 = (unsafe { Coord_Cell_47((*this).Coord) });
                        let _object: *mut ObjectClass = this;
                        MapClass::Overlap_Up(
                            &raw mut (*Map_81_get_mut()),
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
    pub SpeedAccum: u32,
    pub SpeedAdd: MPHType,
}
impl FlyClass {
    pub unsafe fn construct_default(this: *mut Self) {
        (&raw mut (*this).SpeedAccum).write(0_u32);
        (&raw mut (*this).SpeedAdd).write(MPHType_MPH_IMMOBILE);
    }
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
    pub unsafe fn Physics(this: *mut Self, mut coord: *mut u32, mut facing: u8) -> ImpactType {
        if (((*this).SpeedAdd as i32) != (MPHType_MPH_IMMOBILE as i32)) {
            let mut actual: i32 = (((*this).SpeedAdd as i32) + ((*this).SpeedAccum as i32));
            let mut quot: i32 = ((actual) / ((256) / (24)));
            let mut rem: i32 = ((actual) % ((256) / (24)));
            (*this).SpeedAccum = (rem as u32);
            actual -= rem;
            let mut old: u32 = (*coord);
            if (quot != 0) {
                let mut newcoord: u32 = 0_u32;
                newcoord = (unsafe { Coord_Move_58((*coord), facing, (actual as u16)) });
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
    pub unsafe fn construct_default(this: *mut Self) {
        (&raw mut (*this).Timer).write(0_u8);
        (&raw mut (*this).Arming).write(0_u8);
        (&raw mut (*this).HeadTo).write(0_u32);
        (&raw mut (*this).Proximity).write(0_i16);
    }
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
        (*this).Proximity = ((unsafe { Distance_48(location, target) }) as i16);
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
            proximity = (unsafe { Distance_48(newlocation, (*this).HeadTo) });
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
    pub Type: AnimType,
    pub OwnerHouse: HousesType,
    pub SortTarget: i32,
    pub AttachedObject: *mut ObjectClass,
    pub DeletedCount: i32,
    pub SortAboveCalls: i32,
    pub LastSortTarget: i32,
    pub AttachCalls: i32,
    pub SetOwnerCalls: i32,
    pub LastSetOwner: HousesType,
    pub Loops: i32,
}
impl AnimClass {
pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        ObjectClass::construct_1(this as *mut ObjectClass, x);
        (&raw mut (*this).Type).write(AnimType_ANIM_NONE);
        (&raw mut (*this).OwnerHouse).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).SortTarget).write((0 as i32));
        (&raw mut (*this).AttachedObject).write(std::ptr::null_mut());
        (&raw mut (*this).DeletedCount).write(0);
        (&raw mut (*this).SortAboveCalls).write(0);
        (&raw mut (*this).LastSortTarget).write((0 as i32));
        (&raw mut (*this).AttachCalls).write(0);
        (&raw mut (*this).SetOwnerCalls).write(0);
        (&raw mut (*this).LastSetOwner).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).Loops).write(1);
    }
pub unsafe fn operator_delete(mut ptr: *mut c_void) {
        if !(ptr).is_null() {
            (*(ptr as *mut AnimClass)).DeletedCount.postfix_inc();
        }
        (unsafe {
            AnimPoolClass::Free(
                &raw mut (*Anims_103_get_mut()),
                (ptr as *mut AnimClass),
            )
        });
    }
pub unsafe fn Sort_Above(this: *mut Self, mut target: i32) {
        (*this).SortAboveCalls.postfix_inc();
        (*this).LastSortTarget = target;
        (*this).SortTarget = target;
    }
pub unsafe fn Attach_To(this: *mut Self, mut obj: *mut ObjectClass) {
        (*this).AttachCalls.postfix_inc();
        (*this).AttachedObject = obj;
    }
pub unsafe fn Set_Owner(this: *mut Self, mut owner: HousesType) {
        (*this).SetOwnerCalls.postfix_inc();
        (*this).LastSetOwner = owner;
        (*this).OwnerHouse = owner;
    }
pub unsafe fn Make_Invisible(this: *mut Self) {}
pub unsafe fn Make_Visible(this: *mut Self) {}
pub unsafe fn Do_Atom_Damage(mut ownerhouse: HousesType, mut cell: i16) {
        (*DoAtomDamageCalls_104_get_mut()).postfix_inc();
        (*LastAtomHouse_105_get_mut()) = ownerhouse;
        (*LastAtomCell_106_get_mut()) = cell;
    }
pub unsafe fn construct_2(
        this: *mut Self,
        mut animnum: AnimType,
        mut coord: u32,
        mut timedelay: u8,
        mut loop_: c_char,
    ) {
        ObjectClass::construct_2(this as *mut ObjectClass, RTTIType_RTTI_ANIM, unsafe { AnimPoolClass::ID(&raw const (*Anims_103_get_mut()), this) });
        (&raw mut (*this).Type).write(animnum);
        (&raw mut (*this).OwnerHouse).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).SortTarget).write((0 as i32));
        (&raw mut (*this).AttachedObject).write(std::ptr::null_mut());
        (&raw mut (*this).DeletedCount).write(0);
        (&raw mut (*this).SortAboveCalls).write(0);
        (&raw mut (*this).LastSortTarget).write((0 as i32));
        (&raw mut (*this).AttachCalls).write(0);
        (&raw mut (*this).SetOwnerCalls).write(0);
        (&raw mut (*this).LastSetOwner).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).Loops).write(1);
        (*this).Coord = coord;
    }
pub unsafe fn operator_new(mut _a0: usize) -> *mut c_void {
        let mut ptr: *mut c_void = (unsafe {
            AnimPoolClass::Allocate(
                &raw mut (*Anims_103_get_mut()),
            )
        });
        if !((ptr).is_null()) {
            (unsafe { AbstractClass::Set_Active(&raw mut (*(ptr as *mut AbstractClass))) });
        } else {
            (unsafe { GlyphX_Debug_Print_118(c"AnimClass::operator new FAILED".as_ptr()) });
            return ((*AnimDummyStorage_136_get_mut())
                .as_mut_ptr() as *mut c_void);
        }
        return (ptr);
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BulletPoolClass {
    pub AllocateCalls: i32,
    pub FreeCalls: i32,
    pub FreeAllCalls: i32,
}
impl Default for BulletPoolClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BulletPoolClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BulletTypeHeap {}
#[repr(C)]
#[derive(Clone)]
pub struct BulletClass {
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

    pub Fly: FlyClass,
    pub Fuse: FuseClass,
    pub Class: CCPtr_BulletTypeClass_,
    pub Payback: *mut TechnoClass,
    pub PrimaryFacing: FacingClass,
    pub IsInaccurate: u32,
    pub IsToAnimate: u32,
    pub IsLocked: u32,
    pub TarCom: i32,
    pub MaxSpeed: i32,
    pub Warhead: WarheadType,
    pub SaveLoadPadding: [u8; 32],
}
impl BulletClass {
pub unsafe fn operator_new_2(
        mut _a0: usize,
        mut ptr: *mut c_void,
    ) -> *mut c_void {
        return (ptr);
    }
pub unsafe fn construct_2(
        this: *mut Self,
        mut id: BulletType,
        mut target: i32,
        mut payback: *mut TechnoClass,
        mut strength: i32,
        mut warhead: WarheadType,
        mut speed: i32,
    ) {
        ObjectClass::construct_2(this as *mut ObjectClass, RTTIType_RTTI_BULLET, unsafe { BulletPoolClass::ID(&raw const (*Bullets_107_get_mut()), this) });
        FlyClass::construct_default(&raw mut (*this).Fly);
        FuseClass::construct_default(&raw mut (*this).Fuse);
        (&raw mut (*this).Class).write(
            (unsafe {
                BulletTypeHeap::Ptr(
                    &raw const (*BulletTypes_108_get_mut()),
                    (id as i32),
                )
            }),
        );
        (&raw mut (*this).Payback).write(payback);
        FacingClass::construct_1(&raw mut (*this).PrimaryFacing, (anon_16_DIR_N as u8));
        (&raw mut (*this).IsInaccurate).write((false as u32));
        (&raw mut (*this).IsToAnimate).write((false as u32));
        (&raw mut (*this).IsLocked).write((true as u32));
        (&raw mut (*this).TarCom).write(target);
        (&raw mut (*this).MaxSpeed).write(speed);
        (&raw mut (*this).Warhead).write(warhead);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);
        (*this).Strength = (strength as i16);
        (*this).Height = (anon_83_FLIGHT_LEVEL as i32);
    }
pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        ObjectClass::construct_1(this as *mut ObjectClass, x);
        FlyClass::construct_1(&raw mut (*this).Fly, x);
        FuseClass::construct_1(&raw mut (*this).Fuse, x);
        CCPtr_BulletTypeClass_::construct_1(&raw mut (*this).Class, x);
        (&raw mut (*this).Payback).write(std::ptr::null_mut());
        
        (&raw mut (*this).IsInaccurate).write(0_u32);
        (&raw mut (*this).IsToAnimate).write(0_u32);
        (&raw mut (*this).IsLocked).write(0_u32);
        (&raw mut (*this).TarCom).write(0_i32);
        (&raw mut (*this).MaxSpeed).write(0_i32);
        (&raw mut (*this).Warhead).write((0 as c_char));
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);
    }
pub unsafe fn to_BulletType(this: *const Self) -> BulletType {
        return (*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .Type;
    }
pub unsafe fn operator_new_1(mut _a0: usize) -> *mut c_void {
        let mut ptr: *mut c_void = (unsafe {
            BulletPoolClass::Allocate(
                &raw mut (*Bullets_107_get_mut()),
            )
        });
        if !(ptr).is_null() {
            (unsafe { AbstractClass::Set_Active(&raw mut (*(ptr as *mut AbstractClass))) });
        }
        return (ptr);
    }
pub unsafe fn operator_delete(mut ptr: *mut c_void) {
        if !(ptr).is_null() {
            (*(ptr as *mut BulletClass)).IsActive = (false as u32);
        }
        (unsafe {
            BulletPoolClass::Free(
                &raw mut (*Bullets_107_get_mut()),
                (ptr as *mut BulletClass),
            )
        });
    }
    pub unsafe fn destroy(this: *mut Self) {
        if (*GameActive_69_get_mut()) {
            if ((!(((*this).Payback).is_null()))
                && (((unsafe { AbstractClass::What_Am_I(&raw const (*(((*this).Payback) as *mut AbstractClass))) }) as i32)
                    == (RTTIType_RTTI_INFANTRY as i32)))
                && ((*(*((*this).Payback as *mut InfantryClass)).Class).IsDog != 0)
            {
                let dog: *mut InfantryClass = ((*this).Payback as *mut InfantryClass);
                if !(dog).is_null() {
                    let mut unlimbo: bool = false;
                    let dogface: u8 =
                        (unsafe { FacingClass::to_u8(&raw const (*dog).PrimaryFacing) });
                    let mut newcoord: u32 = (*this).Coord;
                    if (((unsafe {
                        ObjectClass::Can_Enter_Cell(this as *mut ObjectClass, (newcoord as i16), FacingType_FACING_NONE)
                    }) as i32)
                        != (MoveType_MOVE_OK as i32))
                    {
                        newcoord = ((unsafe {
                            MapClass::Nearby_Location(
                                &raw const (*Map_81_get_mut()),
                                (unsafe { Coord_Cell_47(newcoord) }),
                                (*(*dog).Class).Speed,
                                -1_i32,
                                0,
                                false,
                                0,
                            )
                        }) as u32);
                    }
                    {
                        let mut i: i32 = -1_i32;
                        'loop_: while ((i) < (8)) {
                            'for_body: {
                                if ((i) != (-1_i32)) {
                                    newcoord = (unsafe {
                                        Adjacent_Cell_44((*this).Coord, ((i) as FacingType))
                                    });
                                }
                                (*ScenarioInit_70_get_mut())
                                    .postfix_inc();
                                if (unsafe {
                                    let _dir: u8 = (unsafe {
                                        FacingClass::to_u8(&raw const (*dog).PrimaryFacing)
                                    });
                                    InfantryClass::Unlimbo(&raw mut (*dog), newcoord, _dir)
                                }) {
                                    (unsafe {
                                        InfantryClass::Mark(&raw mut (*dog), MarkType_MARK_DOWN)
                                    });
                                    (unsafe {
                                        InfantryClass::Do_Action(
                                            &raw mut (*dog),
                                            DoType_DO_DOG_MAUL,
                                            true,
                                        )
                                    });
                                    if ((*dog).WasSelected != 0) {
                                        (unsafe { InfantryClass::Select(&raw mut (*dog), false) });
                                    }
                                    (*ScenarioInit_70_get_mut())
                                    .postfix_dec();
                                    unlimbo = true;
                                    break 'loop_;
                                }
                                (*ScenarioInit_70_get_mut())
                                    .postfix_dec();
                            }
                            i.postfix_inc();
                        }
                    }
                    (*this).Payback = std::ptr::null_mut();
                    if !(unlimbo) {
                        InfantryClass::operator_delete(dog as *mut c_void);
                    }
                }
            }
            (unsafe { ObjectClass::Limbo(this as *mut ObjectClass) });
        }
        (unsafe {
            CCPtr_BulletTypeClass_::operator_assign_10(&raw mut (*this).Class, std::ptr::null_mut())
        });
        (*this).Payback = std::ptr::null_mut();    }
pub unsafe fn Occupy_List(&self, _a0: bool) -> *const i16 {
        ();
        ();
        if ((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) })).IsGigundo
            != 0)
        {
            return ((*_list_113_get_mut()).as_mut_ptr())
                .cast_const();
        }
        if ((self.Height) > (0)) {
            let mut ptr: *const i16 = (unsafe { Coord_Spillage_List_63(self.Coord, 5) });
            let mut index: i32 = 0;
            let cell1: i16 = (unsafe { Coord_Cell_47(self.Coord) });
            'loop_: while (((*ptr.offset((index) as isize)) as i32) != (32767)) {
                (*_list_114_get_mut())[(index) as usize] =
                    (*ptr.offset((index) as isize));
                index.postfix_inc();
            }
            let mut coord: u32 = (unsafe {
                let _start: u32 = self.Coord;
                let _distance: u16 = (self.Height as u16);
                Coord_Move_58(_start, (anon_16_DIR_N as u8), _distance)
            });
            let cell2: i16 = (unsafe { Coord_Cell_47(coord) });
            ptr = (unsafe { Coord_Spillage_List_63(coord, 5) });
            'loop_: while (((*ptr) as i32) != (32767)) {
                (*_list_114_get_mut())
                    [(index.postfix_inc()) as usize] =
                    ((((*ptr) as i32) + ((cell2 as i32) - (cell1 as i32))) as i16);
                ptr.postfix_inc();
            }
            (*_list_114_get_mut())[(index) as usize] =
                32767_i16;
            return ((*_list_114_get_mut()).as_mut_ptr())
                .cast_const();
        }
        return (unsafe { Coord_Spillage_List_63(self.Coord, 10) });
    }
pub unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        ();
        ();
        if (unsafe { ObjectClass::Mark((self as *mut BulletClass) as *mut ObjectClass, mark) }) {
            if !((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) }))
                .IsInvisible
                != 0)
            {
                (unsafe {
                    let _cell: i16 = (unsafe { Coord_Cell_47(self.Coord) });
                    let _list: *const i16 = (unsafe { self.Occupy_List(false) });
                    DisplayClass::Refresh_Cells(&raw mut (*(Map_81_get_mut() as *mut MapClass as *mut DisplayClass)),
                        _cell,
                        _list,
                    )
                });
            }
            return (true);
        }
        return (false);
    }
pub unsafe fn AI(&mut self) {
        ();
        ();
        let mut coord: u32 = 0_u32;
        (unsafe { ObjectClass::AI((self as *mut BulletClass) as *mut ObjectClass) });
        if !(self.IsActive != 0) {
            return;
        }
        let mut forced: bool = false;
        if (((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) }))
            .IsArcing
            != 0)
            || ((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) }))
                .IsDropping
                != 0))
            && (!(self.IsFalling != 0))
        {
            forced = true;
        }
        if ((((*Frame_68_get_mut()) & (1)) != 0)
            && (((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) })).ROT
                as i32)
                != (0)))
            && (unsafe { Target_Legal_112(self.TarCom) })
        {
            (unsafe {
                let _facing: u8 = (unsafe {
                    let _coord1: u32 = self.Coord;
                    let _coord2: u32 = (unsafe { As_Coord_75(self.TarCom) });
                    Direction256_41(_coord1, _coord2)
                });
                FacingClass::Set_Desired(&raw mut self.PrimaryFacing, _facing)
            });
        }
        coord = self.Coord;
        if ((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) }))
            .IsFlameEquipped
            != 0)
        {
            if (self.IsToAnimate != 0) {
                if ((unsafe {
                    stricmp_19(
                        ((*(unsafe {
                            CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .GraphicName
                        .as_mut_ptr())
                        .cast_const(),
                        c"FB1".as_ptr(),
                    )
                }) == (0))
                {
                    {
                        let mut __p: *mut AnimClass = (AnimClass::operator_new(std::mem::size_of::<AnimClass>()) as *mut AnimClass);
                        if !__p.is_null() { AnimClass::construct_2(
                            __p,
                            AnimType_ANIM_FBALL_FADE,
                            coord,
                            1_u8,
                            (1 as c_char),
                        ); }
                        __p
                    };
                } else {
                    {
                        let mut __p: *mut AnimClass = (AnimClass::operator_new(std::mem::size_of::<AnimClass>()) as *mut AnimClass);
                        if !__p.is_null() { AnimClass::construct_2(
                            __p,
                            AnimType_ANIM_SMOKE_PUFF,
                            coord,
                            1_u8,
                            (1 as c_char),
                        ); }
                        __p
                    };
                }
            }
            self.IsToAnimate = (!(self.IsToAnimate != 0) as u32);
        }
        if ((unsafe { FacingClass::Is_Rotating(&raw const self.PrimaryFacing) }) != 0) {
            (unsafe {
                let _rate: i32 =
                    ((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) }))
                        .ROT as i32);
                FacingClass::Rotation_Adjust(&raw mut self.PrimaryFacing, _rate)
            });
        }
        'switch: {
            match {
                ((unsafe {
                    let _facing: u8 =
                        (unsafe { FacingClass::to_u8(&raw const self.PrimaryFacing) });
                    FlyClass::Physics(&raw mut (*self).Fly, &mut coord, _facing)
                }) as i32)
            } {
                __v if __v == (ImpactType_IMPACT_EDGE as i32) => {
                    (unsafe { self.Mark(MarkType_MARK_CHANGE) });
                    if (!((self.Payback).is_null()))
                        && (((*(unsafe {
                            CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .Type as i32)
                            == (BulletType_BULLET_GPS_SATELLITE as i32))
                    {
                        let mut reveal: bool = false;
                        if (((*Session_72_get_mut()).Type
                            as i32)
                            != (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                        {
                            if (((*self.Payback).House)
                                == (*PlayerPtr_73_get_mut()))
                            {
                                reveal = true;
                            }
                        } else {
                            if ((*(*self.Payback).House).IsHuman != 0) {
                                reveal = true;
                            }
                        }
                        if reveal {
                            if !(unsafe {
                                RadarClass::Is_Radar_Active(&raw mut (*(Map_81_get_mut() as *mut MapClass as *mut RadarClass)),
                                )
                            }) {
                                (unsafe {
                                    RadarClass::Radar_Activate(&raw mut (*(Map_81_get_mut() as *mut MapClass as *mut RadarClass)),
                                        1,
                                    )
                                });
                            }
                            {
                                let mut cell: i16 = 0_i16;
                                'loop_: while ((cell as i32) < ((128) * (128))) {
                                    'for_body: {
                                        (unsafe {
                                            DisplayClass::Map_Cell(&raw mut (*(Map_81_get_mut() as *mut MapClass as *mut DisplayClass)),
                                                cell,
                                                (*self.Payback).House,
                                                true,
                                                true,
                                            )
                                        });
                                    }
                                    cell.postfix_inc();
                                }
                            }
                            (unsafe {
                                RadarClass::Flag_To_Redraw(&raw mut (*(Map_81_get_mut() as *mut MapClass as *mut RadarClass)),
                                    true,
                                )
                            });
                        }
                        (*(*self.Payback).House).IsGPSActive = (true as u32);
                        (*(*self.Payback).House).IsVisionary = (true as u32);
                    }
                    BulletClass::destroy(self as *mut BulletClass);
                            BulletClass::operator_delete(self as *mut BulletClass as *mut c_void);
                    break 'switch;
                }
                _ => {
                    (unsafe { self.Mark(MarkType_MARK_CHANGE) });
                    if (((*(unsafe {
                        CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class)
                    }))
                    .Type as i32)
                        == (BulletType_BULLET_NUKE_UP as i32))
                    {
                        if !((self.Payback).is_null()) {
                            if ((unsafe {
                                let _target: i32 = (unsafe {
                                    AbstractClass::As_Target(&raw const (*((self).Payback as *mut AbstractClass)))
                                });
                                AbstractClass::Distance_14((self as *mut BulletClass) as *mut AbstractClass, _target)
                            }) > (3072))
                            {
                                BulletClass::destroy(self as *mut BulletClass);
                            BulletClass::operator_delete(self as *mut BulletClass as *mut c_void);
                                return;
                            }
                        }
                    }
                    self.Coord = coord;
                    if !(forced) {
                        forced = (unsafe {
                            let _coord: *mut u32 = &mut self.Coord;
                            BulletClass::Is_Forced_To_Explode(
                                (self as *mut BulletClass).cast_const(),
                                _coord,
                            )
                        });
                    }
                    if (!(forced))
                        && (((*(unsafe {
                            CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .IsDropping
                            != 0)
                            || (!(unsafe {
                                let _newlocation: u32 = self.Coord;
                                FuseClass::Fuse_Checkup(&raw mut (*self).Fuse, _newlocation)
                            })))
                    {
                        if ((*(unsafe {
                            CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .IsDegenerate
                            != 0)
                            && ((self.Strength as i32) > (5))
                        {
                            self.Strength.postfix_dec();
                        }
                    } else {
                        (unsafe {
                            BulletClass::Bullet_Explodes((self as *mut BulletClass), forced)
                        });
                        BulletClass::destroy(self as *mut BulletClass);
                            BulletClass::operator_delete(self as *mut BulletClass as *mut c_void);
                    }
                    break 'switch;
                }
            }
        };
    }
pub unsafe fn Shape_Number(this: *const Self) -> i32 {
        let mut shapenum: i32 = 0;
        if !((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .IsFaceless
            != 0)
        {
            shapenum = ((*BodyShape_85_get_mut())[(unsafe {
                Dir_To_32_37((unsafe { FacingClass::to_u8(&raw const (*this).PrimaryFacing) }))
            })
                as usize] as i32);
        }
        if (((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .Tumble)
            > (0))
        {
            shapenum = ((shapenum as i64)
                + (((*Frame_68_get_mut()) as i64)
                    % ((*(unsafe {
                        CCPtr_BulletTypeClass_::operator_arrow(&raw const (*this).Class)
                    }))
                    .Tumble as i64))) as i32;
        }
        return (shapenum);
    }
pub unsafe fn Draw_It(&self, mut x: i32, mut y: i32, window: WindowNumberType) {
        ();
        ();
        if ((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) }))
            .IsInvisible
            != 0)
        {
            return;
        }
        let shapeptr: *const c_void =
            (unsafe { ObjectClass::Get_Image_Data((self as *const BulletClass) as *const ObjectClass) });
        if (shapeptr).is_null() {
            return;
        }
        let mut shapenum: i32 = (unsafe { BulletClass::Shape_Number((self as *const BulletClass)) });
        if ((self.Height) > (0))
            && ((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) }))
                .IsShadow
                != 0)
        {
            if ((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) }))
                .IsParachuted
                != 0)
            {
                (unsafe {
                    let _object: *const ObjectClass = (self as *const BulletClass) as *const ObjectClass;
                    let _x: i32 =
                        ((x) + (unsafe { Lepton_To_Pixel_29((((self.Height) / (2)) as u16)) }));
                    CC_Draw_Shape_111(
                        _object,
                        (unsafe {
                            AnimTypeClass::Get_Image_Data(
                                &raw const (*(unsafe {
                                    AnimTypeClass::As_Reference(AnimType_ANIM_PARA_BOMB)
                                })),
                            )
                        }),
                        1,
                        _x,
                        ((y) + (10)),
                        window,
                        ((((512) | (32)) | (16)) | (256)),
                        std::ptr::null(),
                        ((*UnitShadow_78_get_mut())
                            .as_mut_ptr() as *const c_void),
                        (anon_16_DIR_N as u8),
                        256_i64,
                        0,
                        0,
                    )
                });
            } else {
                (unsafe {
                    CC_Draw_Shape_111(((self as *const BulletClass) as *const ObjectClass),
                        shapeptr,
                        shapenum,
                        x,
                        y,
                        window,
                        ((((512) | (32)) | (16)) | (256)),
                        std::ptr::null(),
                        ((*UnitShadow_78_get_mut())
                            .as_mut_ptr() as *const c_void),
                        (anon_16_DIR_N as u8),
                        256_i64,
                        0,
                        0,
                    )
                });
            }
            y -= (unsafe { Lepton_To_Pixel_29((self.Height as u16)) });
        }
        let mut flags: i32 = 0;
        if ((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) }))
            .IsTranslucent
            != 0)
        {
            flags = 4096;
        }
        if ((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) }))
            .IsSubSurface
            != 0)
        {
            (unsafe {
                CC_Draw_Shape_111(((self as *const BulletClass) as *const ObjectClass),
                    shapeptr,
                    shapenum,
                    x,
                    y,
                    window,
                    (((((flags) | (512)) | (32)) | (16)) | (256)),
                    std::ptr::null(),
                    ((*FadingShade_77_get_mut()).as_mut_ptr()
                        as *const c_void),
                    (anon_16_DIR_N as u8),
                    256_i64,
                    0,
                    0,
                )
            });
        } else {
            (unsafe {
                CC_Draw_Shape_111(((self as *const BulletClass) as *const ObjectClass),
                    shapeptr,
                    shapenum,
                    x,
                    y,
                    window,
                    (((flags) | (32)) | (16)),
                    std::ptr::null(),
                    ((*UnitShadow_78_get_mut()).as_mut_ptr()
                        as *const c_void),
                    (anon_16_DIR_N as u8),
                    256_i64,
                    0,
                    0,
                )
            });
        }
    }
pub unsafe fn Init() {
        (unsafe {
            BulletPoolClass::Free_All(
                &raw mut (*Bullets_107_get_mut()),
            )
        });
    }
pub unsafe fn Detach(&mut self, target: i32, all: bool) {
        ();
        ();
        let obj: *mut ObjectClass = (unsafe { As_Object_110(target, true) });
        if (!((self.Payback).is_null())) && ((obj) == ((self).Payback as *mut ObjectClass)) {
            if (((unsafe { AbstractClass::What_Am_I(&raw const (*((self).Payback as *mut AbstractClass))) }) as i32)
                != (RTTIType_RTTI_INFANTRY as i32))
                || (!((*(*(self.Payback as *mut InfantryClass)).Class).IsDog != 0))
            {
                self.Payback = std::ptr::null_mut();
            }
        }
        if (all) && ((target) == (self.TarCom)) {
            self.TarCom = (0 as i32);
        }
    }
pub unsafe fn Unlimbo(&mut self, mut coord: u32, mut dir: u8) -> bool {
        ();
        ();
        if !((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) })).IsHigh
            != 0)
        {
            self.Height = 0;
        }
        if (unsafe {
            ObjectClass::Unlimbo((self as *mut BulletClass) as *mut ObjectClass, coord, (anon_16_DIR_N as u8))
        }) {
            (unsafe {
                let _object: *const ObjectClass = (self as *mut BulletClass) as *const ObjectClass;
                let _layer: LayerType = (unsafe { self.In_Which_Layer() });
                DisplayClass::Remove(&raw mut (*(Map_81_get_mut() as *mut MapClass as *mut DisplayClass)),
                    _object,
                    _layer,
                )
            });
            let mut tcoord: u32 = (unsafe { As_Coord_75(self.TarCom) });
            if (((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) })).ROT
                as i32)
                == (0))
                && (!((*(unsafe {
                    CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class)
                }))
                .IsDropping
                    != 0))
            {
                dir = (unsafe { AbstractClass::Direction_11((self as *mut BulletClass) as *mut AbstractClass, tcoord) });
            }
            if ((self.IsInaccurate != 0)
                || ((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) }))
                    .IsInaccurate
                    != 0))
                || (((unsafe { Is_Target_Cell_9(self.TarCom) })
                    || (unsafe { Is_Target_Infantry_10(self.TarCom) }))
                    && (((self.Warhead as i32) == (WarheadType_WARHEAD_AP as i32))
                        || ((*(unsafe {
                            CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .IsFueled
                            != 0)))
            {
                if ((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) }))
                    .IsArcing
                    != 0)
                {
                    let mut scatterdist: i32 =
                        (((unsafe { Distance_48(coord, tcoord) }) / (16)) - (64));
                    scatterdist = (unsafe {
                        min_17(
                            scatterdist,
                            (*Rule_71_get_mut()).HomingScatter,
                        )
                    });
                    scatterdist = (unsafe { max_18(scatterdist, 0) });
                    dir = ((((dir as i32) + ((unsafe { Random_Pick_50(0, 10) }) - (5))) & (255))
                        as u8);
                    tcoord = (unsafe {
                        Coord_Scatter_59(
                            tcoord,
                            ((unsafe { Random_Pick_50(0, scatterdist) }) as u32),
                            false,
                        )
                    });
                } else {
                    let mut scatterdist: i32 =
                        (((unsafe { Distance_48(coord, tcoord) }) / (16)) - (64));
                    scatterdist = (unsafe {
                        min_17(
                            scatterdist,
                            (*Rule_71_get_mut())
                                .BallisticScatter,
                        )
                    });
                    scatterdist = (unsafe { max_18(scatterdist, 0) });
                    tcoord = (unsafe {
                        Coord_Move_58(
                            tcoord,
                            dir,
                            ((unsafe { Random_Pick_50(0, scatterdist) }) as u16),
                        )
                    });
                }
            }
            if ((self.MaxSpeed) == (MPHType_MPH_LIGHT_SPEED as i32))
                && ((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) }))
                    .IsInvisible
                    != 0)
            {
                self.Coord = tcoord;
            }
            let mut range: i32 = 255;
            if !((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) }))
                .IsDropping
                != 0)
            {
                range = (((unsafe { Distance_48(tcoord, self.Coord) }) / (self.MaxSpeed)) + (4));
            }
            let mut speed: i32 = self.MaxSpeed;
            if ((speed) == (MPHType_MPH_LIGHT_SPEED as i32)) {
                speed = (MPHType_MPH_IMMOBILE as i32);
            }
            if ((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) }))
                .IsArcing
                != 0)
            {
                speed = ((self.MaxSpeed)
                    + ((unsafe {
                        AbstractClass::Distance_15((self as *mut BulletClass) as *mut AbstractClass, tcoord)
                    }) / (32)));
                speed = (unsafe { max_18(speed, 25) });
            }
            if !((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) }))
                .IsDropping
                != 0)
            {
                (unsafe {
                    FlyClass::Fly_Speed(&raw mut (*self).Fly, 255, ((speed) as MPHType))
                });
            }
            (unsafe {
                let _location: u32 = self.Coord;
                let _arming: i32 = (if (!((unsafe { As_Aircraft_109(self.TarCom, true) })
                    .is_null()))
                {
                    0
                } else {
                    (*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) }))
                        .Arming
                });
                FuseClass::Arm_Fuse(&raw mut (*self).Fuse,
                    _location,
                    tcoord,
                    range,
                    _arming,
                )
            });
            self.Riser = 0;
            if ((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) }))
                .IsArcing
                != 0)
            {
                self.IsFalling = (true as u32);
                self.Height = 1;
                self.Riser = ((((unsafe {
                    AbstractClass::Distance_15((self as *mut BulletClass) as *mut AbstractClass, tcoord)
                }) / (2))
                    / ((speed) + (1)))
                    * ((*Rule_71_get_mut()).Gravity));
                self.Riser = (unsafe { max_18(self.Riser, 10) });
            }
            if ((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) }))
                .IsDropping
                != 0)
            {
                self.IsFalling = (true as u32);
                self.Height = (anon_83_FLIGHT_LEVEL as i32);
                self.Riser = 0;
                if ((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) }))
                    .IsParachuted
                    != 0)
                {
                    let mut anim: *mut AnimClass = {
                        let mut __p: *mut AnimClass = (AnimClass::operator_new(std::mem::size_of::<AnimClass>()) as *mut AnimClass);
                        if !__p.is_null() { AnimClass::construct_2(
                            __p,
                            AnimType_ANIM_PARA_BOMB,
                            (unsafe { self.Target_Coord() }),
                            0_u8,
                            (1 as c_char),
                        ); }
                        __p
                    };
                    if !(anim).is_null() {
                        (unsafe {
                            AnimClass::Attach_To(&raw mut (*anim), ((self as *mut BulletClass) as *mut ObjectClass))
                        });
                    }
                }
            }
            (unsafe {
                let _object: *const ObjectClass = (self as *mut BulletClass) as *const ObjectClass;
                let _layer: LayerType = (unsafe { self.In_Which_Layer() });
                DisplayClass::Submit(&raw mut (*(Map_81_get_mut() as *mut MapClass as *mut DisplayClass)),
                    _object,
                    _layer,
                )
            });
            self.PrimaryFacing = {
                let mut __v: FacingClass = std::mem::zeroed();
                FacingClass::construct_1(&raw mut __v, dir);
                __v
            };
            return (true);
        }
        return (false);
    }
pub unsafe fn Target_Coord(&self) -> u32 {
        ();
        ();
        return (unsafe {
            let _coord1: u32 = (unsafe { XY_Coord_26(0_u16, (-self.Height as u16)) });
            let _coord2: u32 = self.Coord;
            Coord_Add_32(_coord1, _coord2)
        });
    }
pub unsafe fn Sort_Y(&self) -> u32 {
        ();
        ();
        return (unsafe {
            Coord_Move_58(self.Coord, (anon_16_DIR_S as u8), (((256) / (2)) as u16))
        });
    }
pub unsafe fn In_Which_Layer(&self) -> LayerType {
        if ((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) }))
            .IsSubSurface
            != 0)
        {
            return (LayerType_LAYER_SURFACE);
        }
        return (unsafe { ObjectClass::In_Which_Layer(((self as *const BulletClass) as *const ObjectClass).cast_const()) });
    }
pub unsafe fn Is_Forced_To_Explode(this: *const Self, mut coord: *mut u32) -> bool {
        (*coord) = (*this).Coord;
        let mut cellptr: *const CellClass = (&mut (*(unsafe {
            MapClass::operator_index_2(
                &raw mut (*Map_81_get_mut()),
                (*coord),
            )
        })) as *mut CellClass)
            .cast_const();
        if ((!((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .IsHigh
            != 0))
            && (((*cellptr).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)))
            && ((*(unsafe { OverlayTypeClass::As_Reference((*cellptr).Overlay) })).IsHigh != 0)
        {
            (*coord) = (unsafe { Cell_Coord_28((unsafe { Coord_Cell_47((*coord)) })) });
            return (true);
        }
        if ((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .IsSubSurface
            != 0)
        {
            let mut d: i32 = (unsafe {
                Distance_48(
                    (unsafe { Coord_Fraction_31((*coord)) }),
                    (unsafe { XY_Coord_26((((256) / (2)) as u16), (((256) / (2)) as u16)) }),
                )
            });
            if (((unsafe { CellClass::Land_Type(&raw const (*cellptr)) }) as i32)
                != (LandType_LAND_WATER as i32))
                || ((((d) < ((256) / (3)))
                    && (!((unsafe { CellClass::Cell_Techno(&raw const (*cellptr), 0, 0) })
                        .is_null())))
                    && ((unsafe { CellClass::Cell_Techno(&raw const (*cellptr), 0, 0) })
                        != ((*this).Payback)))
            {
                if !((unsafe { CellClass::Cell_Techno(&raw const (*cellptr), 0, 0) }).is_null()) {
                    (*coord) = (unsafe {
                        ObjectClass::Target_Coord(
                            &raw const (*(unsafe { CellClass::Cell_Techno(&raw const (*cellptr), 0, 0) } as *mut TechnoClass as *const ObjectClass)),
                        )
                    });
                }
                if (unsafe { CellClass::Is_Bridge_Here(&raw const (*cellptr)) }) {
                    (*coord) = (unsafe { Coord_Snap_30((*coord)) });
                }
                return (true);
            }
        }
        if (((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .IsAntiAircraft
            != 0)
            && (!(unsafe { As_Aircraft_109((*this).TarCom, true) }).is_null()))
            && ((unsafe {
                let _target: i32 = (*this).TarCom;
                AbstractClass::Distance_14(this as *mut AbstractClass, _target)
            }) < (128))
        {
            return (true);
        }
        return (false);
    }
pub unsafe fn Bullet_Explodes(this: *mut Self, mut forced: bool) {
        if (((!(((*this).Payback).is_null()))
            && (((unsafe { AbstractClass::What_Am_I(&raw const (*(((*this).Payback) as *mut AbstractClass))) }) as i32)
                == (RTTIType_RTTI_INFANTRY as i32)))
            && ((*(*((*this).Payback as *mut InfantryClass)).Class).IsDog != 0))
            || ((((!(forced))
                && (!((*(unsafe {
                    CCPtr_BulletTypeClass_::operator_arrow(&raw const (*this).Class)
                }))
                .IsArcing
                    != 0)))
                && (((*(unsafe {
                    CCPtr_BulletTypeClass_::operator_arrow(&raw const (*this).Class)
                }))
                .ROT as i32)
                    == (0)))
                && ((unsafe { FuseClass::Fuse_Target(&raw mut (*this).Fuse) }) != 0))
        {
            (*this).Coord = (unsafe { FuseClass::Fuse_Target(&raw mut (*this).Fuse) });
        }
        if (!(unsafe { Is_Target_Aircraft_13((*this).TarCom) }))
            || (((unsafe {
                AircraftClass::In_Which_Layer(
                    &raw const (*(unsafe { As_Aircraft_109((*this).TarCom, true) }).cast_const()),
                )
            }) as i32)
                == (LayerType_LAYER_GROUND as i32))
        {
            (unsafe {
                let _coord: u32 = (*this).Coord;
                let _strength: i32 = ((*this).Strength as i32);
                let _source: *mut TechnoClass = (*this).Payback;
                let _warhead: WarheadType = (*this).Warhead;
                Explosion_Damage_115(_coord, _strength, _source, _warhead)
            });
            if !((*this).IsActive != 0) {
                return;
            }
        } else {
            if ((unsafe {
                let _target: i32 = (*this).TarCom;
                AbstractClass::Distance_14(this as *mut AbstractClass, _target)
            }) < (128))
            {
                let mut object: *mut AircraftClass =
                    (unsafe { As_Aircraft_109((*this).TarCom, true) });
                let mut str: i32 = ((*this).Strength as i32);
                if !(object).is_null() {
                    (unsafe {
                        let _warhead: WarheadType = (*this).Warhead;
                        let _source: *mut TechnoClass = (*this).Payback;
                        ObjectClass::Take_Damage(&raw mut (*(object as *mut ObjectClass)),
                            &mut str,
                            0,
                            _warhead,
                            _source,
                            false,
                        )
                    });
                }
            }
        }
        if ((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .IsInvisible
            != 0)
        {
            (*this).Coord = (unsafe { Coord_Scatter_59((*this).Coord, 32_u32, false) });
        }
        let mut cellptr: *const CellClass = (&mut (*(unsafe {
            MapClass::operator_index_2(
                &raw mut (*Map_81_get_mut()),
                (*this).Coord,
            )
        })) as *mut CellClass)
            .cast_const();
        let mut land: LandType = (unsafe { CellClass::Land_Type(&raw const (*cellptr)) });
        if (unsafe { Is_Target_Aircraft_13((*this).TarCom) })
            && (((unsafe {
                AircraftClass::In_Which_Layer(
                    &raw const (*(unsafe { As_Aircraft_109((*this).TarCom, true) }).cast_const()),
                )
            }) as i32)
                == (LayerType_LAYER_TOP as i32))
        {
            land = LandType_LAND_NONE;
        }
        let mut anim: AnimType = (unsafe {
            let _damage: i32 = ((*this).Strength as i32);
            let _warhead: WarheadType = (*this).Warhead;
            Combat_Anim_116(_damage, _warhead, land)
        });
        if (((anim as i32) >= (AnimType_ANIM_WATER_EXP1 as i32))
            && ((anim as i32) <= (AnimType_ANIM_WATER_EXP3 as i32)))
            && (unsafe { Is_Target_Vessel_11((*this).TarCom) })
        {
            if (((unsafe { Coord_Cell_47((*this).Coord) }) as i32)
                == ((unsafe {
                    Coord_Cell_47(
                        (unsafe {
                            ObjectClass::Center_Coord(&raw const (*(unsafe { As_Vessel_117((*this).TarCom, true) } as *mut VesselClass as *const ObjectClass)),
                            )
                        }),
                    )
                }) as i32))
            {
                anim = (((AnimType_ANIM_VEH_HIT1 as i32)
                    + ((anim as i32) - (AnimType_ANIM_WATER_EXP1 as i32)))
                    as AnimType);
            }
        }
        if ((anim as i32) != (AnimType_ANIM_NONE as i32)) {
            let mut aptr: *mut AnimClass = {
                let mut __p: *mut AnimClass = (AnimClass::operator_new(std::mem::size_of::<AnimClass>()) as *mut AnimClass);
                if !__p.is_null() { AnimClass::construct_2(__p, anim, (*this).Coord, 0_u8, (1 as c_char)); }
                __p
            };
            if !(aptr).is_null() {
                (unsafe { AnimClass::Sort_Above(&raw mut (*aptr), (*this).TarCom) });
            }
            if (!(!(aptr).is_null())) && ((anim as i32) == (AnimType_ANIM_ATOM_BLAST as i32)) {
                (unsafe { GlyphX_Debug_Print_118(c"FAILED to create ANIM_ATOM_BLAST".as_ptr()) });
                let mut house: HousesType = HousesType_HOUSE_NONE;
                if !((*this).Payback).is_null() {
                    house = (*(*(*(*this).Payback).House).Class).House;
                }
                (unsafe {
                    AnimClass::Do_Atom_Damage(house, (unsafe { Coord_Cell_47((*this).Coord) }))
                });
            } else if ((!(aptr).is_null()) && ((anim as i32) == (AnimType_ANIM_ATOM_BLAST as i32)))
                && (((*aptr).OwnerHouse as i32) == (HousesType_HOUSE_NONE as i32))
            {
                if ((!((*this).Payback).is_null()) && (!((*(*this).Payback).House).is_null()))
                    && (!((*(*(*this).Payback).House).Class).is_null())
                {
                    (unsafe {
                        AnimClass::Set_Owner(
                            &raw mut (*aptr),
                            (*(*(*(*this).Payback).House).Class).House,
                        )
                    });
                }
            }
        }
        if (!((*this).Payback).is_null())
            && (((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .Type as i32)
                == (BulletType_BULLET_GPS_SATELLITE as i32))
        {
            let mut reveal: bool = false;
            if (((*Session_72_get_mut()).Type as i32)
                != (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
            {
                if (((*(*this).Payback).House)
                    == (*PlayerPtr_73_get_mut()))
                {
                    reveal = true;
                }
            } else {
                if ((*(*(*this).Payback).House).IsHuman != 0) {
                    reveal = true;
                }
            }
            if reveal {
                if !(unsafe {
                    RadarClass::Is_Radar_Active(&raw mut (*(Map_81_get_mut() as *mut MapClass as *mut RadarClass)),
                    )
                }) {
                    (unsafe {
                        RadarClass::Radar_Activate(&raw mut (*(Map_81_get_mut() as *mut MapClass as *mut RadarClass)),
                            1,
                        )
                    });
                }
                {
                    let mut cell: i16 = 0_i16;
                    'loop_: while ((cell as i32) < ((128) * (128))) {
                        'for_body: {
                            (unsafe {
                                DisplayClass::Map_Cell(&raw mut (*(Map_81_get_mut() as *mut MapClass as *mut DisplayClass)),
                                    cell,
                                    (*(*this).Payback).House,
                                    true,
                                    true,
                                )
                            });
                        }
                        cell.postfix_inc();
                    }
                }
                (unsafe {
                    RadarClass::Flag_To_Redraw(&raw mut (*(Map_81_get_mut() as *mut MapClass as *mut RadarClass)),
                        true,
                    )
                });
            }
            (*(*(*this).Payback).House).IsGPSActive = (true as u32);
            (*(*(*this).Payback).House).IsVisionary = (true as u32);
        }
    }
unsafe fn Code_Pointers(&mut self) {}
unsafe fn Decode_Pointers(&mut self) {}
pub unsafe fn Assign_Target(&mut self, target: i32) {
        self.TarCom = target;
    }
pub unsafe fn Class_Of(&self) -> *const ObjectTypeClass {
        return &(*(unsafe { CCPtr_BulletTypeClass_::operator_deref(&raw const self.Class) } as *const BulletTypeClass as *const ObjectTypeClass));
    }
pub unsafe fn Overlap_List(&self) -> *const i16 {
        return (unsafe { self.Occupy_List(false) });
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _list_113_SyncCell<T>(T);
impl<T> std::ops::Deref for _list_113_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _list_113_SyncCell<T> {}
unsafe impl<T> Send for _list_113_SyncCell<T> {}

unsafe fn __static_init__list_113() -> _list_113_SyncCell<[i16; 19]> {
    _list_113_SyncCell(unsafe { 
    [
        (-1_i32 as i16),
        0_i16,
        1_i16,
        ((((128) * (1)) - (1)) as i16),
        (((128) * (1)) as i16),
        ((((128) * (1)) + (1)) as i16),
        ((((-128_i32) * (1)) - (1)) as i16),
        (((-128_i32) * (1)) as i16),
        ((((-128_i32) * (1)) + (1)) as i16),
        ((((128) * (2)) - (1)) as i16),
        (((128) * (2)) as i16),
        ((((128) * (2)) + (1)) as i16),
        ((((-128_i32) * (2)) - (1)) as i16),
        (((-128_i32) * (2)) as i16),
        ((((-128_i32) * (2)) + (1)) as i16),
        ((((-128_i32) * (3)) - (1)) as i16),
        (((-128_i32) * (3)) as i16),
        ((((-128_i32) * (3)) + (1)) as i16),
        32767_i16,
    ]

    })
}

/// The static, initialised exactly once.
pub static _list_113: std::sync::OnceLock<_list_113_SyncCell<[i16; 19]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _list_113_get() -> &'static [i16; 19] {
    &_list_113.get_or_init(|| unsafe { __static_init__list_113() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _list_113_get_mut() -> &'static mut [i16; 19] {
    let cell = _list_113.get_or_init(|| unsafe { __static_init__list_113() });
    &mut (*(cell as *const _list_113_SyncCell<[i16; 19]> as *mut _list_113_SyncCell<[i16; 19]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _list_114_SyncCell<T>(T);
impl<T> std::ops::Deref for _list_114_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _list_114_SyncCell<T> {}
unsafe impl<T> Send for _list_114_SyncCell<T> {}

unsafe fn __static_init__list_114() -> _list_114_SyncCell<[i16; 25]> {
    _list_114_SyncCell(unsafe {  [0_i16; 25] 
    })
}

/// The static, initialised exactly once.
pub static _list_114: std::sync::OnceLock<_list_114_SyncCell<[i16; 25]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _list_114_get() -> &'static [i16; 25] {
    &_list_114.get_or_init(|| unsafe { __static_init__list_114() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _list_114_get_mut() -> &'static mut [i16; 25] {
    let cell = _list_114.get_or_init(|| unsafe { __static_init__list_114() });
    &mut (*(cell as *const _list_114_SyncCell<[i16; 25]> as *mut _list_114_SyncCell<[i16; 25]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Frame_68_SyncCell<T>(T);
impl<T> std::ops::Deref for Frame_68_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Frame_68_SyncCell<T> {}
unsafe impl<T> Send for Frame_68_SyncCell<T> {}

unsafe fn __static_init_Frame_68() -> Frame_68_SyncCell<i32> {
    Frame_68_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Frame_68: std::sync::OnceLock<Frame_68_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Frame_68_get() -> &'static i32 {
    &Frame_68.get_or_init(|| unsafe { __static_init_Frame_68() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Frame_68_get_mut() -> &'static mut i32 {
    let cell = Frame_68.get_or_init(|| unsafe { __static_init_Frame_68() });
    &mut (*(cell as *const Frame_68_SyncCell<i32> as *mut Frame_68_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameActive_69_SyncCell<T>(T);
impl<T> std::ops::Deref for GameActive_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameActive_69_SyncCell<T> {}
unsafe impl<T> Send for GameActive_69_SyncCell<T> {}

unsafe fn __static_init_GameActive_69() -> GameActive_69_SyncCell<bool> {
    GameActive_69_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static GameActive_69: std::sync::OnceLock<GameActive_69_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameActive_69_get() -> &'static bool {
    &GameActive_69.get_or_init(|| unsafe { __static_init_GameActive_69() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameActive_69_get_mut() -> &'static mut bool {
    let cell = GameActive_69.get_or_init(|| unsafe { __static_init_GameActive_69() });
    &mut (*(cell as *const GameActive_69_SyncCell<bool> as *mut GameActive_69_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioInit_70_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioInit_70_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioInit_70_SyncCell<T> {}
unsafe impl<T> Send for ScenarioInit_70_SyncCell<T> {}

unsafe fn __static_init_ScenarioInit_70() -> ScenarioInit_70_SyncCell<i32> {
    ScenarioInit_70_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static ScenarioInit_70: std::sync::OnceLock<ScenarioInit_70_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_70_get() -> &'static i32 {
    &ScenarioInit_70.get_or_init(|| unsafe { __static_init_ScenarioInit_70() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_70_get_mut() -> &'static mut i32 {
    let cell = ScenarioInit_70.get_or_init(|| unsafe { __static_init_ScenarioInit_70() });
    &mut (*(cell as *const ScenarioInit_70_SyncCell<i32> as *mut ScenarioInit_70_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RandomPickCalls_49_SyncCell<T>(T);
impl<T> std::ops::Deref for RandomPickCalls_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RandomPickCalls_49_SyncCell<T> {}
unsafe impl<T> Send for RandomPickCalls_49_SyncCell<T> {}

unsafe fn __static_init_RandomPickCalls_49() -> RandomPickCalls_49_SyncCell<i32> {
    RandomPickCalls_49_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static RandomPickCalls_49: std::sync::OnceLock<RandomPickCalls_49_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RandomPickCalls_49_get() -> &'static i32 {
    &RandomPickCalls_49.get_or_init(|| unsafe { __static_init_RandomPickCalls_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RandomPickCalls_49_get_mut() -> &'static mut i32 {
    let cell = RandomPickCalls_49.get_or_init(|| unsafe { __static_init_RandomPickCalls_49() });
    &mut (*(cell as *const RandomPickCalls_49_SyncCell<i32> as *mut RandomPickCalls_49_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Rule_71_SyncCell<T>(T);
impl<T> std::ops::Deref for Rule_71_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Rule_71_SyncCell<T> {}
unsafe impl<T> Send for Rule_71_SyncCell<T> {}

unsafe fn __static_init_Rule_71() -> Rule_71_SyncCell<RulesStub> {
    Rule_71_SyncCell(unsafe { 
    {
        let mut __v: RulesStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Rule_71: std::sync::OnceLock<Rule_71_SyncCell<RulesStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Rule_71_get() -> &'static RulesStub {
    &Rule_71.get_or_init(|| unsafe { __static_init_Rule_71() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Rule_71_get_mut() -> &'static mut RulesStub {
    let cell = Rule_71.get_or_init(|| unsafe { __static_init_Rule_71() });
    &mut (*(cell as *const Rule_71_SyncCell<RulesStub> as *mut Rule_71_SyncCell<RulesStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Session_72_SyncCell<T>(T);
impl<T> std::ops::Deref for Session_72_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Session_72_SyncCell<T> {}
unsafe impl<T> Send for Session_72_SyncCell<T> {}

unsafe fn __static_init_Session_72() -> Session_72_SyncCell<SessionStub> {
    Session_72_SyncCell(unsafe { 
    {
        let mut __v: SessionStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Session_72: std::sync::OnceLock<Session_72_SyncCell<SessionStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Session_72_get() -> &'static SessionStub {
    &Session_72.get_or_init(|| unsafe { __static_init_Session_72() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Session_72_get_mut() -> &'static mut SessionStub {
    let cell = Session_72.get_or_init(|| unsafe { __static_init_Session_72() });
    &mut (*(cell as *const Session_72_SyncCell<SessionStub> as *mut Session_72_SyncCell<SessionStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerPtr_73_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerPtr_73_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerPtr_73_SyncCell<T> {}
unsafe impl<T> Send for PlayerPtr_73_SyncCell<T> {}

unsafe fn __static_init_PlayerPtr_73() -> PlayerPtr_73_SyncCell<*mut HouseClass> {
    PlayerPtr_73_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static PlayerPtr_73: std::sync::OnceLock<PlayerPtr_73_SyncCell<*mut HouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_73_get() -> &'static *mut HouseClass {
    &PlayerPtr_73.get_or_init(|| unsafe { __static_init_PlayerPtr_73() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_73_get_mut() -> &'static mut *mut HouseClass {
    let cell = PlayerPtr_73.get_or_init(|| unsafe { __static_init_PlayerPtr_73() });
    &mut (*(cell as *const PlayerPtr_73_SyncCell<*mut HouseClass> as *mut PlayerPtr_73_SyncCell<*mut HouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Map_81_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_81_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_81_SyncCell<T> {}
unsafe impl<T> Send for Map_81_SyncCell<T> {}

unsafe fn __static_init_Map_81() -> Map_81_SyncCell<MapClass> {
    Map_81_SyncCell(unsafe { 
    {
        let mut __v: MapClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Map_81: std::sync::OnceLock<Map_81_SyncCell<MapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_81_get() -> &'static MapClass {
    &Map_81.get_or_init(|| unsafe { __static_init_Map_81() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_81_get_mut() -> &'static mut MapClass {
    let cell = Map_81.get_or_init(|| unsafe { __static_init_Map_81() });
    &mut (*(cell as *const Map_81_SyncCell<MapClass> as *mut Map_81_SyncCell<MapClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Logic_82_SyncCell<T>(T);
impl<T> std::ops::Deref for Logic_82_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Logic_82_SyncCell<T> {}
unsafe impl<T> Send for Logic_82_SyncCell<T> {}

unsafe fn __static_init_Logic_82() -> Logic_82_SyncCell<LogicStub> {
    Logic_82_SyncCell(unsafe { 
    {
        let mut __v: LogicStub = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Logic_82: std::sync::OnceLock<Logic_82_SyncCell<LogicStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Logic_82_get() -> &'static LogicStub {
    &Logic_82.get_or_init(|| unsafe { __static_init_Logic_82() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Logic_82_get_mut() -> &'static mut LogicStub {
    let cell = Logic_82.get_or_init(|| unsafe { __static_init_Logic_82() });
    &mut (*(cell as *const Logic_82_SyncCell<LogicStub> as *mut Logic_82_SyncCell<LogicStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubMapCells_76_SyncCell<T>(T);
impl<T> std::ops::Deref for StubMapCells_76_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubMapCells_76_SyncCell<T> {}
unsafe impl<T> Send for StubMapCells_76_SyncCell<T> {}

unsafe fn __static_init_StubMapCells_76() -> StubMapCells_76_SyncCell<Box<[CellClass]>> {
    StubMapCells_76_SyncCell(vec![CellClass::default(); 16384].into_boxed_slice())
}

/// The static, initialised exactly once.
pub static StubMapCells_76: std::sync::OnceLock<StubMapCells_76_SyncCell<Box<[CellClass]>>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubMapCells_76_get() -> &'static [CellClass] {
    &StubMapCells_76.get_or_init(|| unsafe { __static_init_StubMapCells_76() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubMapCells_76_get_mut() -> &'static mut [CellClass] {
    let cell = StubMapCells_76.get_or_init(|| unsafe { __static_init_StubMapCells_76() });
    &mut (*(cell as *const StubMapCells_76_SyncCell<Box<[CellClass]>> as *mut StubMapCells_76_SyncCell<Box<[CellClass]>>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FadingShade_77_SyncCell<T>(T);
impl<T> std::ops::Deref for FadingShade_77_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FadingShade_77_SyncCell<T> {}
unsafe impl<T> Send for FadingShade_77_SyncCell<T> {}

unsafe fn __static_init_FadingShade_77() -> FadingShade_77_SyncCell<[u8; 256]> {
    FadingShade_77_SyncCell(unsafe {  [0_u8; 256] 
    })
}

/// The static, initialised exactly once.
pub static FadingShade_77: std::sync::OnceLock<FadingShade_77_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FadingShade_77_get() -> &'static [u8; 256] {
    &FadingShade_77.get_or_init(|| unsafe { __static_init_FadingShade_77() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FadingShade_77_get_mut() -> &'static mut [u8; 256] {
    let cell = FadingShade_77.get_or_init(|| unsafe { __static_init_FadingShade_77() });
    &mut (*(cell as *const FadingShade_77_SyncCell<[u8; 256]> as *mut FadingShade_77_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitShadow_78_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitShadow_78_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitShadow_78_SyncCell<T> {}
unsafe impl<T> Send for UnitShadow_78_SyncCell<T> {}

unsafe fn __static_init_UnitShadow_78() -> UnitShadow_78_SyncCell<[u8; 256]> {
    UnitShadow_78_SyncCell(unsafe {  [0_u8; 256] 
    })
}

/// The static, initialised exactly once.
pub static UnitShadow_78: std::sync::OnceLock<UnitShadow_78_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitShadow_78_get() -> &'static [u8; 256] {
    &UnitShadow_78.get_or_init(|| unsafe { __static_init_UnitShadow_78() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitShadow_78_get_mut() -> &'static mut [u8; 256] {
    let cell = UnitShadow_78.get_or_init(|| unsafe { __static_init_UnitShadow_78() });
    &mut (*(cell as *const UnitShadow_78_SyncCell<[u8; 256]> as *mut UnitShadow_78_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TranslucentTable_79_SyncCell<T>(T);
impl<T> std::ops::Deref for TranslucentTable_79_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TranslucentTable_79_SyncCell<T> {}
unsafe impl<T> Send for TranslucentTable_79_SyncCell<T> {}

unsafe fn __static_init_TranslucentTable_79() -> TranslucentTable_79_SyncCell<[u8; 256]> {
    TranslucentTable_79_SyncCell(unsafe {  [0_u8; 256] 
    })
}

/// The static, initialised exactly once.
pub static TranslucentTable_79: std::sync::OnceLock<TranslucentTable_79_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TranslucentTable_79_get() -> &'static [u8; 256] {
    &TranslucentTable_79.get_or_init(|| unsafe { __static_init_TranslucentTable_79() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TranslucentTable_79_get_mut() -> &'static mut [u8; 256] {
    let cell = TranslucentTable_79.get_or_init(|| unsafe { __static_init_TranslucentTable_79() });
    &mut (*(cell as *const TranslucentTable_79_SyncCell<[u8; 256]> as *mut TranslucentTable_79_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WhiteTranslucentTable_80_SyncCell<T>(T);
impl<T> std::ops::Deref for WhiteTranslucentTable_80_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WhiteTranslucentTable_80_SyncCell<T> {}
unsafe impl<T> Send for WhiteTranslucentTable_80_SyncCell<T> {}

unsafe fn __static_init_WhiteTranslucentTable_80() -> WhiteTranslucentTable_80_SyncCell<[u8; 256]> {
    WhiteTranslucentTable_80_SyncCell(unsafe {  [0_u8; 256] 
    })
}

/// The static, initialised exactly once.
pub static WhiteTranslucentTable_80: std::sync::OnceLock<WhiteTranslucentTable_80_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WhiteTranslucentTable_80_get() -> &'static [u8; 256] {
    &WhiteTranslucentTable_80.get_or_init(|| unsafe { __static_init_WhiteTranslucentTable_80() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WhiteTranslucentTable_80_get_mut() -> &'static mut [u8; 256] {
    let cell = WhiteTranslucentTable_80.get_or_init(|| unsafe { __static_init_WhiteTranslucentTable_80() });
    &mut (*(cell as *const WhiteTranslucentTable_80_SyncCell<[u8; 256]> as *mut WhiteTranslucentTable_80_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BodyShape_85_SyncCell<T>(T);
impl<T> std::ops::Deref for BodyShape_85_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BodyShape_85_SyncCell<T> {}
unsafe impl<T> Send for BodyShape_85_SyncCell<T> {}

unsafe fn __static_init_BodyShape_85() -> BodyShape_85_SyncCell<[i16; 32]> {
    BodyShape_85_SyncCell(unsafe {  [0_i16; 32] 
    })
}

/// The static, initialised exactly once.
pub static BodyShape_85: std::sync::OnceLock<BodyShape_85_SyncCell<[i16; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BodyShape_85_get() -> &'static [i16; 32] {
    &BodyShape_85.get_or_init(|| unsafe { __static_init_BodyShape_85() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BodyShape_85_get_mut() -> &'static mut [i16; 32] {
    let cell = BodyShape_85.get_or_init(|| unsafe { __static_init_BodyShape_85() });
    &mut (*(cell as *const BodyShape_85_SyncCell<[i16; 32]> as *mut BodyShape_85_SyncCell<[i16; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawShapeCalls_87_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawShapeCalls_87_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawShapeCalls_87_SyncCell<T> {}
unsafe impl<T> Send for DrawShapeCalls_87_SyncCell<T> {}

unsafe fn __static_init_DrawShapeCalls_87() -> DrawShapeCalls_87_SyncCell<i32> {
    DrawShapeCalls_87_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static DrawShapeCalls_87: std::sync::OnceLock<DrawShapeCalls_87_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeCalls_87_get() -> &'static i32 {
    &DrawShapeCalls_87.get_or_init(|| unsafe { __static_init_DrawShapeCalls_87() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeCalls_87_get_mut() -> &'static mut i32 {
    let cell = DrawShapeCalls_87.get_or_init(|| unsafe { __static_init_DrawShapeCalls_87() });
    &mut (*(cell as *const DrawShapeCalls_87_SyncCell<i32> as *mut DrawShapeCalls_87_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawShapeLastX_88_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawShapeLastX_88_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawShapeLastX_88_SyncCell<T> {}
unsafe impl<T> Send for DrawShapeLastX_88_SyncCell<T> {}

unsafe fn __static_init_DrawShapeLastX_88() -> DrawShapeLastX_88_SyncCell<i32> {
    DrawShapeLastX_88_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static DrawShapeLastX_88: std::sync::OnceLock<DrawShapeLastX_88_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastX_88_get() -> &'static i32 {
    &DrawShapeLastX_88.get_or_init(|| unsafe { __static_init_DrawShapeLastX_88() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastX_88_get_mut() -> &'static mut i32 {
    let cell = DrawShapeLastX_88.get_or_init(|| unsafe { __static_init_DrawShapeLastX_88() });
    &mut (*(cell as *const DrawShapeLastX_88_SyncCell<i32> as *mut DrawShapeLastX_88_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawShapeLastY_89_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawShapeLastY_89_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawShapeLastY_89_SyncCell<T> {}
unsafe impl<T> Send for DrawShapeLastY_89_SyncCell<T> {}

unsafe fn __static_init_DrawShapeLastY_89() -> DrawShapeLastY_89_SyncCell<i32> {
    DrawShapeLastY_89_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static DrawShapeLastY_89: std::sync::OnceLock<DrawShapeLastY_89_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastY_89_get() -> &'static i32 {
    &DrawShapeLastY_89.get_or_init(|| unsafe { __static_init_DrawShapeLastY_89() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastY_89_get_mut() -> &'static mut i32 {
    let cell = DrawShapeLastY_89.get_or_init(|| unsafe { __static_init_DrawShapeLastY_89() });
    &mut (*(cell as *const DrawShapeLastY_89_SyncCell<i32> as *mut DrawShapeLastY_89_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawShapeLastNum_90_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawShapeLastNum_90_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawShapeLastNum_90_SyncCell<T> {}
unsafe impl<T> Send for DrawShapeLastNum_90_SyncCell<T> {}

unsafe fn __static_init_DrawShapeLastNum_90() -> DrawShapeLastNum_90_SyncCell<i32> {
    DrawShapeLastNum_90_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static DrawShapeLastNum_90: std::sync::OnceLock<DrawShapeLastNum_90_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastNum_90_get() -> &'static i32 {
    &DrawShapeLastNum_90.get_or_init(|| unsafe { __static_init_DrawShapeLastNum_90() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastNum_90_get_mut() -> &'static mut i32 {
    let cell = DrawShapeLastNum_90.get_or_init(|| unsafe { __static_init_DrawShapeLastNum_90() });
    &mut (*(cell as *const DrawShapeLastNum_90_SyncCell<i32> as *mut DrawShapeLastNum_90_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawShapeLastWindow_91_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawShapeLastWindow_91_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawShapeLastWindow_91_SyncCell<T> {}
unsafe impl<T> Send for DrawShapeLastWindow_91_SyncCell<T> {}

unsafe fn __static_init_DrawShapeLastWindow_91() -> DrawShapeLastWindow_91_SyncCell<i32> {
    DrawShapeLastWindow_91_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static DrawShapeLastWindow_91: std::sync::OnceLock<DrawShapeLastWindow_91_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastWindow_91_get() -> &'static i32 {
    &DrawShapeLastWindow_91.get_or_init(|| unsafe { __static_init_DrawShapeLastWindow_91() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastWindow_91_get_mut() -> &'static mut i32 {
    let cell = DrawShapeLastWindow_91.get_or_init(|| unsafe { __static_init_DrawShapeLastWindow_91() });
    &mut (*(cell as *const DrawShapeLastWindow_91_SyncCell<i32> as *mut DrawShapeLastWindow_91_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawShapeLastFlags_92_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawShapeLastFlags_92_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawShapeLastFlags_92_SyncCell<T> {}
unsafe impl<T> Send for DrawShapeLastFlags_92_SyncCell<T> {}

unsafe fn __static_init_DrawShapeLastFlags_92() -> DrawShapeLastFlags_92_SyncCell<i32> {
    DrawShapeLastFlags_92_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static DrawShapeLastFlags_92: std::sync::OnceLock<DrawShapeLastFlags_92_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastFlags_92_get() -> &'static i32 {
    &DrawShapeLastFlags_92.get_or_init(|| unsafe { __static_init_DrawShapeLastFlags_92() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastFlags_92_get_mut() -> &'static mut i32 {
    let cell = DrawShapeLastFlags_92.get_or_init(|| unsafe { __static_init_DrawShapeLastFlags_92() });
    &mut (*(cell as *const DrawShapeLastFlags_92_SyncCell<i32> as *mut DrawShapeLastFlags_92_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawShapeLastShape_93_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawShapeLastShape_93_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawShapeLastShape_93_SyncCell<T> {}
unsafe impl<T> Send for DrawShapeLastShape_93_SyncCell<T> {}

unsafe fn __static_init_DrawShapeLastShape_93() -> DrawShapeLastShape_93_SyncCell<*const c_void> {
    DrawShapeLastShape_93_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static DrawShapeLastShape_93: std::sync::OnceLock<DrawShapeLastShape_93_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastShape_93_get() -> &'static *const c_void {
    &DrawShapeLastShape_93.get_or_init(|| unsafe { __static_init_DrawShapeLastShape_93() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastShape_93_get_mut() -> &'static mut *const c_void {
    let cell = DrawShapeLastShape_93.get_or_init(|| unsafe { __static_init_DrawShapeLastShape_93() });
    &mut (*(cell as *const DrawShapeLastShape_93_SyncCell<*const c_void> as *mut DrawShapeLastShape_93_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawShapeLastFading_94_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawShapeLastFading_94_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawShapeLastFading_94_SyncCell<T> {}
unsafe impl<T> Send for DrawShapeLastFading_94_SyncCell<T> {}

unsafe fn __static_init_DrawShapeLastFading_94() -> DrawShapeLastFading_94_SyncCell<*const c_void> {
    DrawShapeLastFading_94_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static DrawShapeLastFading_94: std::sync::OnceLock<DrawShapeLastFading_94_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastFading_94_get() -> &'static *const c_void {
    &DrawShapeLastFading_94.get_or_init(|| unsafe { __static_init_DrawShapeLastFading_94() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastFading_94_get_mut() -> &'static mut *const c_void {
    let cell = DrawShapeLastFading_94.get_or_init(|| unsafe { __static_init_DrawShapeLastFading_94() });
    &mut (*(cell as *const DrawShapeLastFading_94_SyncCell<*const c_void> as *mut DrawShapeLastFading_94_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawShapeLastGhost_95_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawShapeLastGhost_95_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawShapeLastGhost_95_SyncCell<T> {}
unsafe impl<T> Send for DrawShapeLastGhost_95_SyncCell<T> {}

unsafe fn __static_init_DrawShapeLastGhost_95() -> DrawShapeLastGhost_95_SyncCell<*const c_void> {
    DrawShapeLastGhost_95_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static DrawShapeLastGhost_95: std::sync::OnceLock<DrawShapeLastGhost_95_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastGhost_95_get() -> &'static *const c_void {
    &DrawShapeLastGhost_95.get_or_init(|| unsafe { __static_init_DrawShapeLastGhost_95() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastGhost_95_get_mut() -> &'static mut *const c_void {
    let cell = DrawShapeLastGhost_95.get_or_init(|| unsafe { __static_init_DrawShapeLastGhost_95() });
    &mut (*(cell as *const DrawShapeLastGhost_95_SyncCell<*const c_void> as *mut DrawShapeLastGhost_95_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawShapeLastObj_96_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawShapeLastObj_96_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawShapeLastObj_96_SyncCell<T> {}
unsafe impl<T> Send for DrawShapeLastObj_96_SyncCell<T> {}

unsafe fn __static_init_DrawShapeLastObj_96() -> DrawShapeLastObj_96_SyncCell<*const ObjectClass> {
    DrawShapeLastObj_96_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static DrawShapeLastObj_96: std::sync::OnceLock<DrawShapeLastObj_96_SyncCell<*const ObjectClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastObj_96_get() -> &'static *const ObjectClass {
    &DrawShapeLastObj_96.get_or_init(|| unsafe { __static_init_DrawShapeLastObj_96() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastObj_96_get_mut() -> &'static mut *const ObjectClass {
    let cell = DrawShapeLastObj_96.get_or_init(|| unsafe { __static_init_DrawShapeLastObj_96() });
    &mut (*(cell as *const DrawShapeLastObj_96_SyncCell<*const ObjectClass> as *mut DrawShapeLastObj_96_SyncCell<*const ObjectClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ExplosionCalls_97_SyncCell<T>(T);
impl<T> std::ops::Deref for ExplosionCalls_97_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ExplosionCalls_97_SyncCell<T> {}
unsafe impl<T> Send for ExplosionCalls_97_SyncCell<T> {}

unsafe fn __static_init_ExplosionCalls_97() -> ExplosionCalls_97_SyncCell<i32> {
    ExplosionCalls_97_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static ExplosionCalls_97: std::sync::OnceLock<ExplosionCalls_97_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ExplosionCalls_97_get() -> &'static i32 {
    &ExplosionCalls_97.get_or_init(|| unsafe { __static_init_ExplosionCalls_97() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ExplosionCalls_97_get_mut() -> &'static mut i32 {
    let cell = ExplosionCalls_97.get_or_init(|| unsafe { __static_init_ExplosionCalls_97() });
    &mut (*(cell as *const ExplosionCalls_97_SyncCell<i32> as *mut ExplosionCalls_97_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ExplosionLastCoord_98_SyncCell<T>(T);
impl<T> std::ops::Deref for ExplosionLastCoord_98_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ExplosionLastCoord_98_SyncCell<T> {}
unsafe impl<T> Send for ExplosionLastCoord_98_SyncCell<T> {}

unsafe fn __static_init_ExplosionLastCoord_98() -> ExplosionLastCoord_98_SyncCell<u32> {
    ExplosionLastCoord_98_SyncCell(unsafe {  0_u32 
    })
}

/// The static, initialised exactly once.
pub static ExplosionLastCoord_98: std::sync::OnceLock<ExplosionLastCoord_98_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ExplosionLastCoord_98_get() -> &'static u32 {
    &ExplosionLastCoord_98.get_or_init(|| unsafe { __static_init_ExplosionLastCoord_98() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ExplosionLastCoord_98_get_mut() -> &'static mut u32 {
    let cell = ExplosionLastCoord_98.get_or_init(|| unsafe { __static_init_ExplosionLastCoord_98() });
    &mut (*(cell as *const ExplosionLastCoord_98_SyncCell<u32> as *mut ExplosionLastCoord_98_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ExplosionLastStrength_99_SyncCell<T>(T);
impl<T> std::ops::Deref for ExplosionLastStrength_99_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ExplosionLastStrength_99_SyncCell<T> {}
unsafe impl<T> Send for ExplosionLastStrength_99_SyncCell<T> {}

unsafe fn __static_init_ExplosionLastStrength_99() -> ExplosionLastStrength_99_SyncCell<i32> {
    ExplosionLastStrength_99_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static ExplosionLastStrength_99: std::sync::OnceLock<ExplosionLastStrength_99_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ExplosionLastStrength_99_get() -> &'static i32 {
    &ExplosionLastStrength_99.get_or_init(|| unsafe { __static_init_ExplosionLastStrength_99() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ExplosionLastStrength_99_get_mut() -> &'static mut i32 {
    let cell = ExplosionLastStrength_99.get_or_init(|| unsafe { __static_init_ExplosionLastStrength_99() });
    &mut (*(cell as *const ExplosionLastStrength_99_SyncCell<i32> as *mut ExplosionLastStrength_99_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ExplosionLastWarhead_100_SyncCell<T>(T);
impl<T> std::ops::Deref for ExplosionLastWarhead_100_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ExplosionLastWarhead_100_SyncCell<T> {}
unsafe impl<T> Send for ExplosionLastWarhead_100_SyncCell<T> {}

unsafe fn __static_init_ExplosionLastWarhead_100() -> ExplosionLastWarhead_100_SyncCell<WarheadType> {
    ExplosionLastWarhead_100_SyncCell(unsafe {  WarheadType_WARHEAD_NONE 
    })
}

/// The static, initialised exactly once.
pub static ExplosionLastWarhead_100: std::sync::OnceLock<ExplosionLastWarhead_100_SyncCell<WarheadType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ExplosionLastWarhead_100_get() -> &'static WarheadType {
    &ExplosionLastWarhead_100.get_or_init(|| unsafe { __static_init_ExplosionLastWarhead_100() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ExplosionLastWarhead_100_get_mut() -> &'static mut WarheadType {
    let cell = ExplosionLastWarhead_100.get_or_init(|| unsafe { __static_init_ExplosionLastWarhead_100() });
    &mut (*(cell as *const ExplosionLastWarhead_100_SyncCell<WarheadType> as *mut ExplosionLastWarhead_100_SyncCell<WarheadType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ExplosionLastSource_101_SyncCell<T>(T);
impl<T> std::ops::Deref for ExplosionLastSource_101_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ExplosionLastSource_101_SyncCell<T> {}
unsafe impl<T> Send for ExplosionLastSource_101_SyncCell<T> {}

unsafe fn __static_init_ExplosionLastSource_101() -> ExplosionLastSource_101_SyncCell<*mut TechnoClass> {
    ExplosionLastSource_101_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static ExplosionLastSource_101: std::sync::OnceLock<ExplosionLastSource_101_SyncCell<*mut TechnoClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ExplosionLastSource_101_get() -> &'static *mut TechnoClass {
    &ExplosionLastSource_101.get_or_init(|| unsafe { __static_init_ExplosionLastSource_101() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ExplosionLastSource_101_get_mut() -> &'static mut *mut TechnoClass {
    let cell = ExplosionLastSource_101.get_or_init(|| unsafe { __static_init_ExplosionLastSource_101() });
    &mut (*(cell as *const ExplosionLastSource_101_SyncCell<*mut TechnoClass> as *mut ExplosionLastSource_101_SyncCell<*mut TechnoClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GlyphXPrintCalls_102_SyncCell<T>(T);
impl<T> std::ops::Deref for GlyphXPrintCalls_102_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GlyphXPrintCalls_102_SyncCell<T> {}
unsafe impl<T> Send for GlyphXPrintCalls_102_SyncCell<T> {}

unsafe fn __static_init_GlyphXPrintCalls_102() -> GlyphXPrintCalls_102_SyncCell<i32> {
    GlyphXPrintCalls_102_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static GlyphXPrintCalls_102: std::sync::OnceLock<GlyphXPrintCalls_102_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GlyphXPrintCalls_102_get() -> &'static i32 {
    &GlyphXPrintCalls_102.get_or_init(|| unsafe { __static_init_GlyphXPrintCalls_102() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GlyphXPrintCalls_102_get_mut() -> &'static mut i32 {
    let cell = GlyphXPrintCalls_102.get_or_init(|| unsafe { __static_init_GlyphXPrintCalls_102() });
    &mut (*(cell as *const GlyphXPrintCalls_102_SyncCell<i32> as *mut GlyphXPrintCalls_102_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShortenCalls_119_SyncCell<T>(T);
impl<T> std::ops::Deref for ShortenCalls_119_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShortenCalls_119_SyncCell<T> {}
unsafe impl<T> Send for ShortenCalls_119_SyncCell<T> {}

unsafe fn __static_init_ShortenCalls_119() -> ShortenCalls_119_SyncCell<i32> {
    ShortenCalls_119_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static ShortenCalls_119: std::sync::OnceLock<ShortenCalls_119_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShortenCalls_119_get() -> &'static i32 {
    &ShortenCalls_119.get_or_init(|| unsafe { __static_init_ShortenCalls_119() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShortenCalls_119_get_mut() -> &'static mut i32 {
    let cell = ShortenCalls_119.get_or_init(|| unsafe { __static_init_ShortenCalls_119() });
    &mut (*(cell as *const ShortenCalls_119_SyncCell<i32> as *mut ShortenCalls_119_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DoAtomDamageCalls_104_SyncCell<T>(T);
impl<T> std::ops::Deref for DoAtomDamageCalls_104_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DoAtomDamageCalls_104_SyncCell<T> {}
unsafe impl<T> Send for DoAtomDamageCalls_104_SyncCell<T> {}

unsafe fn __static_init_DoAtomDamageCalls_104() -> DoAtomDamageCalls_104_SyncCell<i32> {
    DoAtomDamageCalls_104_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static DoAtomDamageCalls_104: std::sync::OnceLock<DoAtomDamageCalls_104_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DoAtomDamageCalls_104_get() -> &'static i32 {
    &DoAtomDamageCalls_104.get_or_init(|| unsafe { __static_init_DoAtomDamageCalls_104() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DoAtomDamageCalls_104_get_mut() -> &'static mut i32 {
    let cell = DoAtomDamageCalls_104.get_or_init(|| unsafe { __static_init_DoAtomDamageCalls_104() });
    &mut (*(cell as *const DoAtomDamageCalls_104_SyncCell<i32> as *mut DoAtomDamageCalls_104_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastAtomHouse_105_SyncCell<T>(T);
impl<T> std::ops::Deref for LastAtomHouse_105_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastAtomHouse_105_SyncCell<T> {}
unsafe impl<T> Send for LastAtomHouse_105_SyncCell<T> {}

unsafe fn __static_init_LastAtomHouse_105() -> LastAtomHouse_105_SyncCell<HousesType> {
    LastAtomHouse_105_SyncCell(unsafe {  HousesType_HOUSE_NONE 
    })
}

/// The static, initialised exactly once.
pub static LastAtomHouse_105: std::sync::OnceLock<LastAtomHouse_105_SyncCell<HousesType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastAtomHouse_105_get() -> &'static HousesType {
    &LastAtomHouse_105.get_or_init(|| unsafe { __static_init_LastAtomHouse_105() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastAtomHouse_105_get_mut() -> &'static mut HousesType {
    let cell = LastAtomHouse_105.get_or_init(|| unsafe { __static_init_LastAtomHouse_105() });
    &mut (*(cell as *const LastAtomHouse_105_SyncCell<HousesType> as *mut LastAtomHouse_105_SyncCell<HousesType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastAtomCell_106_SyncCell<T>(T);
impl<T> std::ops::Deref for LastAtomCell_106_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastAtomCell_106_SyncCell<T> {}
unsafe impl<T> Send for LastAtomCell_106_SyncCell<T> {}

unsafe fn __static_init_LastAtomCell_106() -> LastAtomCell_106_SyncCell<i16> {
    LastAtomCell_106_SyncCell(unsafe {  0_i16 
    })
}

/// The static, initialised exactly once.
pub static LastAtomCell_106: std::sync::OnceLock<LastAtomCell_106_SyncCell<i16>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastAtomCell_106_get() -> &'static i16 {
    &LastAtomCell_106.get_or_init(|| unsafe { __static_init_LastAtomCell_106() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastAtomCell_106_get_mut() -> &'static mut i16 {
    let cell = LastAtomCell_106.get_or_init(|| unsafe { __static_init_LastAtomCell_106() });
    &mut (*(cell as *const LastAtomCell_106_SyncCell<i16> as *mut LastAtomCell_106_SyncCell<i16>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ExplosionVictim_120_SyncCell<T>(T);
impl<T> std::ops::Deref for ExplosionVictim_120_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ExplosionVictim_120_SyncCell<T> {}
unsafe impl<T> Send for ExplosionVictim_120_SyncCell<T> {}

unsafe fn __static_init_ExplosionVictim_120() -> ExplosionVictim_120_SyncCell<*mut c_void> {
    ExplosionVictim_120_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static ExplosionVictim_120: std::sync::OnceLock<ExplosionVictim_120_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ExplosionVictim_120_get() -> &'static *mut c_void {
    &ExplosionVictim_120.get_or_init(|| unsafe { __static_init_ExplosionVictim_120() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ExplosionVictim_120_get_mut() -> &'static mut *mut c_void {
    let cell = ExplosionVictim_120.get_or_init(|| unsafe { __static_init_ExplosionVictim_120() });
    &mut (*(cell as *const ExplosionVictim_120_SyncCell<*mut c_void> as *mut ExplosionVictim_120_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CombatAnimFixture_121_SyncCell<T>(T);
impl<T> std::ops::Deref for CombatAnimFixture_121_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CombatAnimFixture_121_SyncCell<T> {}
unsafe impl<T> Send for CombatAnimFixture_121_SyncCell<T> {}

unsafe fn __static_init_CombatAnimFixture_121() -> CombatAnimFixture_121_SyncCell<i32> {
    CombatAnimFixture_121_SyncCell(unsafe {  -1_i32 
    })
}

/// The static, initialised exactly once.
pub static CombatAnimFixture_121: std::sync::OnceLock<CombatAnimFixture_121_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CombatAnimFixture_121_get() -> &'static i32 {
    &CombatAnimFixture_121.get_or_init(|| unsafe { __static_init_CombatAnimFixture_121() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CombatAnimFixture_121_get_mut() -> &'static mut i32 {
    let cell = CombatAnimFixture_121.get_or_init(|| unsafe { __static_init_CombatAnimFixture_121() });
    &mut (*(cell as *const CombatAnimFixture_121_SyncCell<i32> as *mut CombatAnimFixture_121_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BULLET_POOL_SLOTS_122_SyncCell<T>(T);
impl<T> std::ops::Deref for BULLET_POOL_SLOTS_122_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BULLET_POOL_SLOTS_122_SyncCell<T> {}
unsafe impl<T> Send for BULLET_POOL_SLOTS_122_SyncCell<T> {}

unsafe fn __static_init_BULLET_POOL_SLOTS_122() -> BULLET_POOL_SLOTS_122_SyncCell<i32> {
    BULLET_POOL_SLOTS_122_SyncCell(unsafe {  32 
    })
}

/// The static, initialised exactly once.
pub static BULLET_POOL_SLOTS_122: std::sync::OnceLock<BULLET_POOL_SLOTS_122_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BULLET_POOL_SLOTS_122_get() -> &'static i32 {
    &BULLET_POOL_SLOTS_122.get_or_init(|| unsafe { __static_init_BULLET_POOL_SLOTS_122() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BULLET_POOL_SLOTS_122_get_mut() -> &'static mut i32 {
    let cell = BULLET_POOL_SLOTS_122.get_or_init(|| unsafe { __static_init_BULLET_POOL_SLOTS_122() });
    &mut (*(cell as *const BULLET_POOL_SLOTS_122_SyncCell<i32> as *mut BULLET_POOL_SLOTS_122_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BulletStorage_123_SyncCell<T>(T);
impl<T> std::ops::Deref for BulletStorage_123_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BulletStorage_123_SyncCell<T> {}
unsafe impl<T> Send for BulletStorage_123_SyncCell<T> {}

unsafe fn __static_init_BulletStorage_123() -> BulletStorage_123_SyncCell<[[u64; 128]; 32]> {
    BulletStorage_123_SyncCell(unsafe {  [[0_u64; 128]; 32] 
    })
}

/// The static, initialised exactly once.
pub static BulletStorage_123: std::sync::OnceLock<BulletStorage_123_SyncCell<[[u64; 128]; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BulletStorage_123_get() -> &'static [[u64; 128]; 32] {
    &BulletStorage_123.get_or_init(|| unsafe { __static_init_BulletStorage_123() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BulletStorage_123_get_mut() -> &'static mut [[u64; 128]; 32] {
    let cell = BulletStorage_123.get_or_init(|| unsafe { __static_init_BulletStorage_123() });
    &mut (*(cell as *const BulletStorage_123_SyncCell<[[u64; 128]; 32]> as *mut BulletStorage_123_SyncCell<[[u64; 128]; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BulletSlotUsed_124_SyncCell<T>(T);
impl<T> std::ops::Deref for BulletSlotUsed_124_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BulletSlotUsed_124_SyncCell<T> {}
unsafe impl<T> Send for BulletSlotUsed_124_SyncCell<T> {}

unsafe fn __static_init_BulletSlotUsed_124() -> BulletSlotUsed_124_SyncCell<[bool; 32]> {
    BulletSlotUsed_124_SyncCell(unsafe {  [false; 32] 
    })
}

/// The static, initialised exactly once.
pub static BulletSlotUsed_124: std::sync::OnceLock<BulletSlotUsed_124_SyncCell<[bool; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BulletSlotUsed_124_get() -> &'static [bool; 32] {
    &BulletSlotUsed_124.get_or_init(|| unsafe { __static_init_BulletSlotUsed_124() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BulletSlotUsed_124_get_mut() -> &'static mut [bool; 32] {
    let cell = BulletSlotUsed_124.get_or_init(|| unsafe { __static_init_BulletSlotUsed_124() });
    &mut (*(cell as *const BulletSlotUsed_124_SyncCell<[bool; 32]> as *mut BulletSlotUsed_124_SyncCell<[bool; 32]>)).0
}
pub unsafe fn Bullet_Slot_Index_125(mut ptr: *const BulletClass) -> i32 {
    if (ptr).is_null() {
        return (-1_i32);
    }
    let mut raw_: *const u8 = (ptr as *const u8);
    {
        let mut i: i32 = 0;
        'loop_: while ((i)
            < (*BULLET_POOL_SLOTS_122_get_mut()))
        {
            'for_body: {
                if ((raw_)
                    == (((*BulletStorage_123_get_mut())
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
struct ANIM_POOL_SLOTS_126_SyncCell<T>(T);
impl<T> std::ops::Deref for ANIM_POOL_SLOTS_126_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ANIM_POOL_SLOTS_126_SyncCell<T> {}
unsafe impl<T> Send for ANIM_POOL_SLOTS_126_SyncCell<T> {}

unsafe fn __static_init_ANIM_POOL_SLOTS_126() -> ANIM_POOL_SLOTS_126_SyncCell<i32> {
    ANIM_POOL_SLOTS_126_SyncCell(unsafe {  32 
    })
}

/// The static, initialised exactly once.
pub static ANIM_POOL_SLOTS_126: std::sync::OnceLock<ANIM_POOL_SLOTS_126_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ANIM_POOL_SLOTS_126_get() -> &'static i32 {
    &ANIM_POOL_SLOTS_126.get_or_init(|| unsafe { __static_init_ANIM_POOL_SLOTS_126() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ANIM_POOL_SLOTS_126_get_mut() -> &'static mut i32 {
    let cell = ANIM_POOL_SLOTS_126.get_or_init(|| unsafe { __static_init_ANIM_POOL_SLOTS_126() });
    &mut (*(cell as *const ANIM_POOL_SLOTS_126_SyncCell<i32> as *mut ANIM_POOL_SLOTS_126_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AnimStorage_127_SyncCell<T>(T);
impl<T> std::ops::Deref for AnimStorage_127_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AnimStorage_127_SyncCell<T> {}
unsafe impl<T> Send for AnimStorage_127_SyncCell<T> {}

unsafe fn __static_init_AnimStorage_127() -> AnimStorage_127_SyncCell<[[u64; 128]; 32]> {
    AnimStorage_127_SyncCell(unsafe {  [[0_u64; 128]; 32] 
    })
}

/// The static, initialised exactly once.
pub static AnimStorage_127: std::sync::OnceLock<AnimStorage_127_SyncCell<[[u64; 128]; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AnimStorage_127_get() -> &'static [[u64; 128]; 32] {
    &AnimStorage_127.get_or_init(|| unsafe { __static_init_AnimStorage_127() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AnimStorage_127_get_mut() -> &'static mut [[u64; 128]; 32] {
    let cell = AnimStorage_127.get_or_init(|| unsafe { __static_init_AnimStorage_127() });
    &mut (*(cell as *const AnimStorage_127_SyncCell<[[u64; 128]; 32]> as *mut AnimStorage_127_SyncCell<[[u64; 128]; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AnimSlotUsed_128_SyncCell<T>(T);
impl<T> std::ops::Deref for AnimSlotUsed_128_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AnimSlotUsed_128_SyncCell<T> {}
unsafe impl<T> Send for AnimSlotUsed_128_SyncCell<T> {}

unsafe fn __static_init_AnimSlotUsed_128() -> AnimSlotUsed_128_SyncCell<[bool; 32]> {
    AnimSlotUsed_128_SyncCell(unsafe {  [false; 32] 
    })
}

/// The static, initialised exactly once.
pub static AnimSlotUsed_128: std::sync::OnceLock<AnimSlotUsed_128_SyncCell<[bool; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AnimSlotUsed_128_get() -> &'static [bool; 32] {
    &AnimSlotUsed_128.get_or_init(|| unsafe { __static_init_AnimSlotUsed_128() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AnimSlotUsed_128_get_mut() -> &'static mut [bool; 32] {
    let cell = AnimSlotUsed_128.get_or_init(|| unsafe { __static_init_AnimSlotUsed_128() });
    &mut (*(cell as *const AnimSlotUsed_128_SyncCell<[bool; 32]> as *mut AnimSlotUsed_128_SyncCell<[bool; 32]>)).0
}
pub unsafe fn Anim_Slot_Index_129(mut ptr: *const AnimClass) -> i32 {
    if (ptr).is_null() {
        return (-1_i32);
    }
    let mut raw_: *const u8 = (ptr as *const u8);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*ANIM_POOL_SLOTS_126_get_mut()))
        {
            'for_body: {
                if ((raw_)
                    == (((*AnimStorage_127_get_mut())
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
struct BulletTypeSlots_130_SyncCell<T>(T);
impl<T> std::ops::Deref for BulletTypeSlots_130_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BulletTypeSlots_130_SyncCell<T> {}
unsafe impl<T> Send for BulletTypeSlots_130_SyncCell<T> {}

unsafe fn __static_init_BulletTypeSlots_130() -> BulletTypeSlots_130_SyncCell<[BulletTypeClass; 32]> {
    BulletTypeSlots_130_SyncCell(unsafe { 
        std::array::from_fn::<_, 32, _>(|_| {
            let mut __v: BulletTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static BulletTypeSlots_130: std::sync::OnceLock<BulletTypeSlots_130_SyncCell<[BulletTypeClass; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BulletTypeSlots_130_get() -> &'static [BulletTypeClass; 32] {
    &BulletTypeSlots_130.get_or_init(|| unsafe { __static_init_BulletTypeSlots_130() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BulletTypeSlots_130_get_mut() -> &'static mut [BulletTypeClass; 32] {
    let cell = BulletTypeSlots_130.get_or_init(|| unsafe { __static_init_BulletTypeSlots_130() });
    &mut (*(cell as *const BulletTypeSlots_130_SyncCell<[BulletTypeClass; 32]> as *mut BulletTypeSlots_130_SyncCell<[BulletTypeClass; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AnimTypeSlots_131_SyncCell<T>(T);
impl<T> std::ops::Deref for AnimTypeSlots_131_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AnimTypeSlots_131_SyncCell<T> {}
unsafe impl<T> Send for AnimTypeSlots_131_SyncCell<T> {}

unsafe fn __static_init_AnimTypeSlots_131() -> AnimTypeSlots_131_SyncCell<[AnimTypeClass; 130]> {
    AnimTypeSlots_131_SyncCell(unsafe { 
        std::array::from_fn::<_, 130, _>(|_| {
            let mut __v: AnimTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static AnimTypeSlots_131: std::sync::OnceLock<AnimTypeSlots_131_SyncCell<[AnimTypeClass; 130]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AnimTypeSlots_131_get() -> &'static [AnimTypeClass; 130] {
    &AnimTypeSlots_131.get_or_init(|| unsafe { __static_init_AnimTypeSlots_131() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AnimTypeSlots_131_get_mut() -> &'static mut [AnimTypeClass; 130] {
    let cell = AnimTypeSlots_131.get_or_init(|| unsafe { __static_init_AnimTypeSlots_131() });
    &mut (*(cell as *const AnimTypeSlots_131_SyncCell<[AnimTypeClass; 130]> as *mut AnimTypeSlots_131_SyncCell<[AnimTypeClass; 130]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OverlayTypeSlots_132_SyncCell<T>(T);
impl<T> std::ops::Deref for OverlayTypeSlots_132_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OverlayTypeSlots_132_SyncCell<T> {}
unsafe impl<T> Send for OverlayTypeSlots_132_SyncCell<T> {}

unsafe fn __static_init_OverlayTypeSlots_132() -> OverlayTypeSlots_132_SyncCell<[OverlayTypeClass; 64]> {
    OverlayTypeSlots_132_SyncCell(unsafe { 
        std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static OverlayTypeSlots_132: std::sync::OnceLock<OverlayTypeSlots_132_SyncCell<[OverlayTypeClass; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OverlayTypeSlots_132_get() -> &'static [OverlayTypeClass; 64] {
    &OverlayTypeSlots_132.get_or_init(|| unsafe { __static_init_OverlayTypeSlots_132() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OverlayTypeSlots_132_get_mut() -> &'static mut [OverlayTypeClass; 64] {
    let cell = OverlayTypeSlots_132.get_or_init(|| unsafe { __static_init_OverlayTypeSlots_132() });
    &mut (*(cell as *const OverlayTypeSlots_132_SyncCell<[OverlayTypeClass; 64]> as *mut OverlayTypeSlots_132_SyncCell<[OverlayTypeClass; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FixtureRegistry_133_SyncCell<T>(T);
impl<T> std::ops::Deref for FixtureRegistry_133_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FixtureRegistry_133_SyncCell<T> {}
unsafe impl<T> Send for FixtureRegistry_133_SyncCell<T> {}

unsafe fn __static_init_FixtureRegistry_133() -> FixtureRegistry_133_SyncCell<[*mut ObjectClass; 128]> {
    FixtureRegistry_133_SyncCell(unsafe {  [std::ptr::null_mut(); 128] 
    })
}

/// The static, initialised exactly once.
pub static FixtureRegistry_133: std::sync::OnceLock<FixtureRegistry_133_SyncCell<[*mut ObjectClass; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FixtureRegistry_133_get() -> &'static [*mut ObjectClass; 128] {
    &FixtureRegistry_133.get_or_init(|| unsafe { __static_init_FixtureRegistry_133() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FixtureRegistry_133_get_mut() -> &'static mut [*mut ObjectClass; 128] {
    let cell = FixtureRegistry_133.get_or_init(|| unsafe { __static_init_FixtureRegistry_133() });
    &mut (*(cell as *const FixtureRegistry_133_SyncCell<[*mut ObjectClass; 128]> as *mut FixtureRegistry_133_SyncCell<[*mut ObjectClass; 128]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FixtureRegistryCount_134_SyncCell<T>(T);
impl<T> std::ops::Deref for FixtureRegistryCount_134_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FixtureRegistryCount_134_SyncCell<T> {}
unsafe impl<T> Send for FixtureRegistryCount_134_SyncCell<T> {}

unsafe fn __static_init_FixtureRegistryCount_134() -> FixtureRegistryCount_134_SyncCell<i32> {
    FixtureRegistryCount_134_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static FixtureRegistryCount_134: std::sync::OnceLock<FixtureRegistryCount_134_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FixtureRegistryCount_134_get() -> &'static i32 {
    &FixtureRegistryCount_134.get_or_init(|| unsafe { __static_init_FixtureRegistryCount_134() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FixtureRegistryCount_134_get_mut() -> &'static mut i32 {
    let cell = FixtureRegistryCount_134.get_or_init(|| unsafe { __static_init_FixtureRegistryCount_134() });
    &mut (*(cell as *const FixtureRegistryCount_134_SyncCell<i32> as *mut FixtureRegistryCount_134_SyncCell<i32>)).0
}
impl BulletPoolClass {
pub unsafe fn ID(this: *const Self, mut ptr: *const BulletClass) -> i32 {
        let mut slot: i32 = (unsafe { Bullet_Slot_Index_125(ptr) });
        return (if ((slot) < (0)) { 0 } else { ((slot) + (1)) });
    }
pub unsafe fn Allocate(this: *mut Self) -> *mut c_void {
        (*this).AllocateCalls.postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*BULLET_POOL_SLOTS_122_get_mut()))
            {
                'for_body: {
                    if !((*BulletSlotUsed_124_get_mut())
                        [(i) as usize])
                    {
                        (*BulletSlotUsed_124_get_mut())
                            [(i) as usize] = true;
                        return ((*BulletStorage_123_get_mut())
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
                < (*BULLET_POOL_SLOTS_122_get_mut()))
            {
                'for_body: {
                    if (*BulletSlotUsed_124_get_mut())
                        [(i) as usize]
                    {
                        (*BulletSlotUsed_124_get_mut())
                            [(i) as usize] = false;
                        freed.postfix_inc();
                    }
                }
                i.postfix_inc();
            }
        }
        return (freed);
    }
pub unsafe fn Free(this: *mut Self, mut ptr: *mut BulletClass) {
        (*this).FreeCalls.postfix_inc();
        let mut slot: i32 = (unsafe { Bullet_Slot_Index_125((ptr).cast_const()) });
        if ((slot) >= (0)) {
            (*BulletSlotUsed_124_get_mut())[(slot) as usize] =
                false;
        }
    }
pub unsafe fn Count(this: *const Self) -> i32 {
        let mut n: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*BULLET_POOL_SLOTS_122_get_mut()))
            {
                'for_body: {
                    if (*BulletSlotUsed_124_get_mut())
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
pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut BulletClass {
        let mut seen: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*BULLET_POOL_SLOTS_122_get_mut()))
            {
                'for_body: {
                    if (*BulletSlotUsed_124_get_mut())
                        [(i) as usize]
                    {
                        if ((seen) == (index)) {
                            return ((*BulletStorage_123_get_mut())[(i) as usize]
                                .as_mut_ptr()
                                as *mut BulletClass);
                        }
                        seen.postfix_inc();
                    }
                }
                i.postfix_inc();
            }
        }
        return std::ptr::null_mut();
    }
pub unsafe fn Raw_Ptr(this: *const Self, mut index: i32) -> *mut BulletClass {
        if ((index) < (1))
            || ((index) > (*BULLET_POOL_SLOTS_122_get_mut()))
        {
            return std::ptr::null_mut();
        }
        return ((*BulletStorage_123_get_mut())
            [((index) - (1)) as usize]
            .as_mut_ptr() as *mut BulletClass);
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bullets_107_SyncCell<T>(T);
impl<T> std::ops::Deref for Bullets_107_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bullets_107_SyncCell<T> {}
unsafe impl<T> Send for Bullets_107_SyncCell<T> {}

unsafe fn __static_init_Bullets_107() -> Bullets_107_SyncCell<BulletPoolClass> {
    Bullets_107_SyncCell(unsafe { 
        {
            let mut __v: BulletPoolClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Bullets_107: std::sync::OnceLock<Bullets_107_SyncCell<BulletPoolClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bullets_107_get() -> &'static BulletPoolClass {
    &Bullets_107.get_or_init(|| unsafe { __static_init_Bullets_107() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bullets_107_get_mut() -> &'static mut BulletPoolClass {
    let cell = Bullets_107.get_or_init(|| unsafe { __static_init_Bullets_107() });
    &mut (*(cell as *const Bullets_107_SyncCell<BulletPoolClass> as *mut Bullets_107_SyncCell<BulletPoolClass>)).0
}
impl BulletTypeHeap {
    pub unsafe fn Ptr(this: *const Self, mut id: i32) -> CCPtr_BulletTypeClass_ {
        if ((id) < (0)) || ((id) >= (32)) {
            return ({
                let mut __v: CCPtr_BulletTypeClass_ = std::mem::zeroed();
                CCPtr_BulletTypeClass_::construct_2(&raw mut __v, std::ptr::null_mut());
                __v
            });
        }
        return ({
            let mut __v: CCPtr_BulletTypeClass_ = std::mem::zeroed();
            CCPtr_BulletTypeClass_::construct_2(
                &raw mut __v,
                (&mut (*BulletTypeSlots_130_get_mut())
                    [(id) as usize] as *mut BulletTypeClass),
            );
            __v
        });
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BulletTypes_108_SyncCell<T>(T);
impl<T> std::ops::Deref for BulletTypes_108_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BulletTypes_108_SyncCell<T> {}
unsafe impl<T> Send for BulletTypes_108_SyncCell<T> {}

unsafe fn __static_init_BulletTypes_108() -> BulletTypes_108_SyncCell<BulletTypeHeap> {
    BulletTypes_108_SyncCell(unsafe {  <BulletTypeHeap>::default() 
    })
}

/// The static, initialised exactly once.
pub static BulletTypes_108: std::sync::OnceLock<BulletTypes_108_SyncCell<BulletTypeHeap>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BulletTypes_108_get() -> &'static BulletTypeHeap {
    &BulletTypes_108.get_or_init(|| unsafe { __static_init_BulletTypes_108() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BulletTypes_108_get_mut() -> &'static mut BulletTypeHeap {
    let cell = BulletTypes_108.get_or_init(|| unsafe { __static_init_BulletTypes_108() });
    &mut (*(cell as *const BulletTypes_108_SyncCell<BulletTypeHeap> as *mut BulletTypes_108_SyncCell<BulletTypeHeap>)).0
}
pub unsafe fn BulletStub_TypeSlot_135(mut id: i32) -> *mut BulletTypeClass {
    if ((id) < (0)) || ((id) >= (32)) {
        return std::ptr::null_mut();
    }
    return (&mut (*BulletTypeSlots_130_get_mut())
        [(id) as usize] as *mut BulletTypeClass);
}
impl AnimPoolClass {
pub unsafe fn ID(this: *const Self, mut ptr: *const AnimClass) -> i32 {
        let mut slot: i32 = (unsafe { Anim_Slot_Index_129(ptr) });
        return (if ((slot) < (0)) { 0 } else { ((slot) + (1)) });
    }
pub unsafe fn Allocate(this: *mut Self) -> *mut c_void {
        (*this).AllocateCalls.postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*ANIM_POOL_SLOTS_126_get_mut()))
            {
                'for_body: {
                    if !((*AnimSlotUsed_128_get_mut())
                        [(i) as usize])
                    {
                        (*AnimSlotUsed_128_get_mut())
                            [(i) as usize] = true;
                        return ((*AnimStorage_127_get_mut())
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
                < (*ANIM_POOL_SLOTS_126_get_mut()))
            {
                'for_body: {
                    if (*AnimSlotUsed_128_get_mut())
                        [(i) as usize]
                    {
                        (*AnimSlotUsed_128_get_mut())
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
        let mut slot: i32 = (unsafe { Anim_Slot_Index_129((ptr).cast_const()) });
        if ((slot) >= (0)) {
            (*AnimSlotUsed_128_get_mut())[(slot) as usize] =
                false;
        }
    }
pub unsafe fn Count(this: *const Self) -> i32 {
        let mut n: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*ANIM_POOL_SLOTS_126_get_mut()))
            {
                'for_body: {
                    if (*AnimSlotUsed_128_get_mut())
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
                < (*ANIM_POOL_SLOTS_126_get_mut()))
            {
                'for_body: {
                    if (*AnimSlotUsed_128_get_mut())
                        [(i) as usize]
                    {
                        if ((seen) == (index)) {
                            return ((*AnimStorage_127_get_mut())[(i) as usize]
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
struct Anims_103_SyncCell<T>(T);
impl<T> std::ops::Deref for Anims_103_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Anims_103_SyncCell<T> {}
unsafe impl<T> Send for Anims_103_SyncCell<T> {}

unsafe fn __static_init_Anims_103() -> Anims_103_SyncCell<AnimPoolClass> {
    Anims_103_SyncCell(unsafe { 
        {
            let mut __v: AnimPoolClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Anims_103: std::sync::OnceLock<Anims_103_SyncCell<AnimPoolClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Anims_103_get() -> &'static AnimPoolClass {
    &Anims_103.get_or_init(|| unsafe { __static_init_Anims_103() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Anims_103_get_mut() -> &'static mut AnimPoolClass {
    let cell = Anims_103.get_or_init(|| unsafe { __static_init_Anims_103() });
    &mut (*(cell as *const Anims_103_SyncCell<AnimPoolClass> as *mut Anims_103_SyncCell<AnimPoolClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AnimDummyStorage_136_SyncCell<T>(T);
impl<T> std::ops::Deref for AnimDummyStorage_136_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AnimDummyStorage_136_SyncCell<T> {}
unsafe impl<T> Send for AnimDummyStorage_136_SyncCell<T> {}

unsafe fn __static_init_AnimDummyStorage_136() -> AnimDummyStorage_136_SyncCell<[u64; 128]> {
    AnimDummyStorage_136_SyncCell(unsafe {  [0_u64; 128] 
    })
}

/// The static, initialised exactly once.
pub static AnimDummyStorage_136: std::sync::OnceLock<AnimDummyStorage_136_SyncCell<[u64; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AnimDummyStorage_136_get() -> &'static [u64; 128] {
    &AnimDummyStorage_136.get_or_init(|| unsafe { __static_init_AnimDummyStorage_136() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AnimDummyStorage_136_get_mut() -> &'static mut [u64; 128] {
    let cell = AnimDummyStorage_136.get_or_init(|| unsafe { __static_init_AnimDummyStorage_136() });
    &mut (*(cell as *const AnimDummyStorage_136_SyncCell<[u64; 128]> as *mut AnimDummyStorage_136_SyncCell<[u64; 128]>)).0
}

pub unsafe fn BulletStub_AnimTypeSlot_137(mut type_: i32) -> *mut AnimTypeClass {
    let mut idx: i32 = ((type_) + (1));
    if ((idx) < (0)) || ((idx) >= (130)) {
        return std::ptr::null_mut();
    }
    return (&mut (*AnimTypeSlots_131_get_mut())[(idx) as usize]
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
        return &mut ((*OverlayTypeSlots_132_get_mut())
            [(idx) as usize]);
    }
}
pub unsafe fn BulletStub_OverlaySlot_138(mut type_: i32) -> *mut OverlayTypeClass {
    let mut idx: i32 = ((type_) + (1));
    if ((idx) < (0)) || ((idx) >= (64)) {
        return std::ptr::null_mut();
    }
    return (&mut (*OverlayTypeSlots_132_get_mut())
        [(idx) as usize] as *mut OverlayTypeClass);
}
pub unsafe fn Stub_RegisterObject_139(mut obj: *mut ObjectClass) {
    if (obj).is_null() {
        return;
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i)
            < (*FixtureRegistryCount_134_get_mut()))
        {
            'for_body: {
                if (((*FixtureRegistry_133_get_mut())
                    [(i) as usize])
                    == (obj))
                {
                    return;
                }
            }
            i.postfix_inc();
        }
    }
    if ((*FixtureRegistryCount_134_get_mut()) < (128)) {
        (*FixtureRegistry_133_get_mut())
            [((*FixtureRegistryCount_134_get_mut())
                .postfix_inc()) as usize] = obj;
    }
}
pub unsafe fn Stub_UnregisterObject_140(mut obj: *mut ObjectClass) {
    {
        let mut i: i32 = 0;
        'loop_: while ((i)
            < (*FixtureRegistryCount_134_get_mut()))
        {
            'for_body: {
                if (((*FixtureRegistry_133_get_mut())
                    [(i) as usize])
                    == (obj))
                {
                    {
                        let mut j: i32 = ((i) + (1));
                        'loop__3: while ((j)
                            < (*FixtureRegistryCount_134_get_mut()))
                        {
                            'for_body_3: {
                                (*FixtureRegistry_133_get_mut())[((j) - (1)) as usize] = (*FixtureRegistry_133_get_mut())[(j) as usize];
                            }
                            j.postfix_inc();
                        }
                    }
                    (*FixtureRegistryCount_134_get_mut())
                        .postfix_dec();
                    return;
                }
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn Stub_ResetRegistry_141() {
    (*FixtureRegistryCount_134_get_mut()) = 0;
}
pub unsafe fn Registry_Find_142(mut target: i32) -> *mut ObjectClass {
    let mut kind: RTTIType = (unsafe { Target_Kind_7(target) });
    let mut val: i32 = ((unsafe { Target_Value_8(target) }) as i32);
    {
        let mut i: i32 = 0;
        'loop_: while ((i)
            < (*FixtureRegistryCount_134_get_mut()))
        {
            'for_body: {
                let mut obj: *mut ObjectClass =
                    (*FixtureRegistry_133_get_mut())
                        [(i) as usize];
                if (((*obj).RTTI as i32) == (kind as i32)) && (((*obj).ID) == (val)) {
                    return (obj);
                }
            }
            i.postfix_inc();
        }
    }
    if ((kind as i32) == (RTTIType_RTTI_BULLET as i32)) {
        return (unsafe {
            BulletPoolClass::Raw_Ptr(&raw const (*Bullets_107_get_mut()), val) as *mut ObjectClass
        });
    }
    if ((kind as i32) == (RTTIType_RTTI_ANIM as i32)) {
        if ((val) >= (1))
            && ((val) <= (*ANIM_POOL_SLOTS_126_get_mut()))
        {
            return ((*AnimStorage_127_get_mut())
                [((val) - (1)) as usize]
                .as_mut_ptr() as *mut ObjectClass);
        }
        return std::ptr::null_mut();
    }
    return std::ptr::null_mut();
}
pub unsafe fn As_Object_110(mut target: i32, mut check_active: bool) -> *mut ObjectClass {
    let mut object: *mut ObjectClass = (unsafe { Registry_Find_142(target) });
    if ((check_active) && (!((object).is_null()))) && (!((*object).IsActive != 0)) {
        object = std::ptr::null_mut();
    }
    return (object);
}
pub unsafe fn As_Aircraft_109(mut target: i32, mut check_active: bool) -> *mut AircraftClass {
    let mut aircraft: *mut AircraftClass = if (unsafe { Is_Target_Aircraft_13(target) }) {
        ((unsafe { Registry_Find_142(target) }) as *mut AircraftClass)
    } else {
        std::ptr::null_mut()
    };
    if ((check_active) && (!((aircraft).is_null()))) && (!((*aircraft).IsActive != 0)) {
        aircraft = std::ptr::null_mut();
    }
    return (aircraft);
}
pub unsafe fn As_Vessel_117(mut target: i32, mut check_active: bool) -> *mut VesselClass {
    let mut vessel: *mut VesselClass = if (unsafe { Is_Target_Vessel_11(target) }) {
        ((unsafe { Registry_Find_142(target) }) as *mut VesselClass)
    } else {
        std::ptr::null_mut()
    };
    if ((check_active) && (!((vessel).is_null()))) && (!((*vessel).IsActive != 0)) {
        vessel = std::ptr::null_mut();
    }
    return (vessel);
}
pub unsafe fn As_Animation_143(mut target: i32, mut check_active: bool) -> *mut AnimClass {
    let mut anim: *mut AnimClass = if (unsafe { Is_Target_Animation_14(target) }) {
        ((unsafe { Registry_Find_142(target) }) as *mut AnimClass)
    } else {
        std::ptr::null_mut()
    };
    if ((check_active) && (!((anim).is_null()))) && (!((*anim).IsActive != 0)) {
        anim = std::ptr::null_mut();
    }
    return (anim);
}
pub unsafe fn As_Building_86(mut target: i32, mut check_active: bool) -> *mut BuildingClass {
    let mut building: *mut BuildingClass = if (unsafe { Is_Target_Building_12(target) }) {
        ((unsafe { Registry_Find_142(target) }) as *mut BuildingClass)
    } else {
        std::ptr::null_mut()
    };
    if ((check_active) && (!((building).is_null()))) && (!((*building).IsActive != 0)) {
        building = std::ptr::null_mut();
    }
    return (building);
}
pub unsafe fn Target_Legal_112(mut target: i32) -> bool {
    if ((target) == (0 as i32)) {
        return (false);
    }
    let mut obj: *mut ObjectClass = (unsafe { As_Object_110(target, false) });
    if !(obj).is_null() {
        return (((*obj).IsActive as i32) != (0));
    }
    return (true);
}
pub unsafe fn As_Coord_75(mut target: i32) -> u32 {
    if (unsafe { Target_Legal_112(target) }) {
        if (unsafe { Is_Target_Cell_9(target) }) {
            let mut v: i32 = ((unsafe { Target_Value_8(target) }) as i32);
            let mut x: i32 = ((((v) & (4095)) << (4)) + (8));
            let mut y: i32 = (((((v) >> (12)) & (4095)) << (4)) + (8));
            return (unsafe { XY_Coord_26((x as u16), (y as u16)) });
        }
        let mut obj: *mut ObjectClass = (unsafe { As_Object_110(target, true) });
        if !((obj).is_null()) {
            return (unsafe { ObjectClass::Target_Coord(&raw const (*(obj).cast_const())) });
        }
    }
    return (0_u32);
}
pub unsafe fn As_Target_144(mut cell: i16) -> i32 {
    let mut x: i32 = (unsafe { Cell_X_24(cell) });
    let mut y: i32 = (unsafe { Cell_Y_25(cell) });
    x <<= 4;
    y <<= 4;
    x += 8;
    y += 8;
    return (unsafe { Build_Target_6(RTTIType_RTTI_CELL, (((y) << (12)) | (x))) });
}
pub unsafe fn As_Target_145(mut coord: u32) -> i32 {
    let mut x: i32 = ((unsafe { Coord_X_22(coord) }) as i32);
    let mut y: i32 = ((unsafe { Coord_Y_23(coord) }) as i32);
    x >>= 4;
    y >>= 4;
    return (unsafe { Build_Target_6(RTTIType_RTTI_CELL, (((y) << (12)) | (x))) });
}
pub unsafe fn Shorten_Attached_Anims_84(mut obj: *mut ObjectClass) {
    (*ShortenCalls_119_get_mut()).postfix_inc();
    if (obj).is_null() {
        return;
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i)
            < (unsafe {
                AnimPoolClass::Count(
                    &raw const (*Anims_103_get_mut()),
                )
            }))
        {
            'for_body: {
                let mut anim: *mut AnimClass = (unsafe {
                    AnimPoolClass::Ptr(
                        &raw const (*Anims_103_get_mut()),
                        i,
                    )
                });
                if (!(anim).is_null()) && (((*anim).AttachedObject) == (obj)) {
                    (*anim).Loops = 0;
                }
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn CC_Draw_Shape_111(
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
    (*DrawShapeCalls_87_get_mut()).postfix_inc();
    (*DrawShapeLastObj_96_get_mut()) = object;
    (*DrawShapeLastShape_93_get_mut()) = shapefile;
    (*DrawShapeLastNum_90_get_mut()) = shapenum;
    (*DrawShapeLastX_88_get_mut()) = x;
    (*DrawShapeLastY_89_get_mut()) = y;
    (*DrawShapeLastWindow_91_get_mut()) = (window as i32);
    (*DrawShapeLastFlags_92_get_mut()) = flags;
    (*DrawShapeLastFading_94_get_mut()) = fadingdata;
    (*DrawShapeLastGhost_95_get_mut()) = ghostdata;
}
pub unsafe fn Explosion_Damage_115(
    mut coord: u32,
    mut strength: i32,
    mut source: *mut TechnoClass,
    mut warhead: WarheadType,
) {
    (*ExplosionCalls_97_get_mut()).postfix_inc();
    (*ExplosionLastCoord_98_get_mut()) = coord;
    (*ExplosionLastStrength_99_get_mut()) = strength;
    (*ExplosionLastSource_101_get_mut()) = source;
    (*ExplosionLastWarhead_100_get_mut()) = warhead;
    if !((*ExplosionVictim_120_get_mut()).is_null()) {
        (*((*ExplosionVictim_120_get_mut())
            as *mut ObjectClass))
            .IsActive = (false as u32);
    }
}
pub unsafe fn Combat_Anim_116(
    mut damage: i32,
    mut warhead: WarheadType,
    mut land: LandType,
) -> AnimType {
    return ((*CombatAnimFixture_121_get_mut()) as AnimType);
}
pub unsafe fn GlyphX_Debug_Print_118(mut message: *const c_char) {
    (*GlyphXPrintCalls_102_get_mut()).postfix_inc();
}
pub unsafe fn BulletStub_SetExplosionVictim_146(mut victim: *mut c_void) {
    (*ExplosionVictim_120_get_mut()) = victim;
}
pub unsafe fn BulletStub_SetCombatAnim_147(mut anim: i32) {
    (*CombatAnimFixture_121_get_mut()) = anim;
}

pub unsafe fn __cpp2rust_init_globals() {
    *PRECISION_20_get();
    *AdjacentCell_34_get();
    *AdjacentCoord_35_get();
    *Facing32Table_36_get();
    *Pixel2Lepton_62_get();
    *Frame_68_get();
    *GameActive_69_get();
    *ScenarioInit_70_get();
    *RandomPickCalls_49_get();
    *Rule_71_get();
    *Session_72_get();
    *PlayerPtr_73_get();
    *Map_81_get();
    *Logic_82_get();
    let _ = StubMapCells_76_get().len();
    *FadingShade_77_get();
    *UnitShadow_78_get();
    *TranslucentTable_79_get();
    *WhiteTranslucentTable_80_get();
    *BodyShape_85_get();
    *DrawShapeCalls_87_get();
    *DrawShapeLastX_88_get();
    *DrawShapeLastY_89_get();
    *DrawShapeLastNum_90_get();
    *DrawShapeLastWindow_91_get();
    *DrawShapeLastFlags_92_get();
    *DrawShapeLastShape_93_get();
    *DrawShapeLastFading_94_get();
    *DrawShapeLastGhost_95_get();
    *DrawShapeLastObj_96_get();
    *ExplosionCalls_97_get();
    *ExplosionLastCoord_98_get();
    *ExplosionLastStrength_99_get();
    *ExplosionLastWarhead_100_get();
    *ExplosionLastSource_101_get();
    *GlyphXPrintCalls_102_get();
    *ShortenCalls_119_get();
    *DoAtomDamageCalls_104_get();
    *LastAtomHouse_105_get();
    *LastAtomCell_106_get();
    *ExplosionVictim_120_get();
    *CombatAnimFixture_121_get();
    *BULLET_POOL_SLOTS_122_get();
    *BulletStorage_123_get();
    *BulletSlotUsed_124_get();
    *ANIM_POOL_SLOTS_126_get();
    *AnimStorage_127_get();
    *AnimSlotUsed_128_get();
    *BulletTypeSlots_130_get();
    *AnimTypeSlots_131_get();
    *OverlayTypeSlots_132_get();
    *FixtureRegistry_133_get();
    *FixtureRegistryCount_134_get();
    *Bullets_107_get();
    *BulletTypes_108_get();
    *Anims_103_get();
    *AnimDummyStorage_136_get();
}
