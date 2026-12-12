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
pub type BulletType = libc::c_char;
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
pub type LayerType = libc::c_char;
pub const LayerType_LAYER_NONE: LayerType = -1;
pub const LayerType_LAYER_SURFACE: LayerType = 0;
pub const LayerType_LAYER_GROUND: LayerType = 1;
pub const LayerType_LAYER_AIR: LayerType = 2;
pub const LayerType_LAYER_TOP: LayerType = 3;
pub const LayerType_LAYER_COUNT: LayerType = 4;
pub const LayerType_LAYER_FIRST: LayerType = 0;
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
pub type SpeedType = libc::c_char;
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
pub type DoType = libc::c_char;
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
pub unsafe fn operator_add_0(mut f1: FacingType, mut f2: FacingType) -> FacingType {
    return ((((f1 as i32) + (f2 as i32)) & (7)) as FacingType);
}
pub unsafe fn operator_add_1(mut f1: FacingType, mut f2: i32) -> FacingType {
    return ((((f1 as i32) + (f2)) & (7)) as FacingType);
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
pub struct NoInitClass {}
impl NoInitClass {
    pub unsafe fn operator_call(this: *const Self) {}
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
pub struct anon_2 {
    pub Lepton: u8,
    pub Cell: u8,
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
pub struct anon_3 {
    pub X: LEPTON_COMPOSITE,
    pub Y: LEPTON_COMPOSITE,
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
pub struct anon_4 {
    pub X: u32,
    pub Y: u32,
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
pub struct anon_5 {
    pub Mantissa: u32,
    pub Exponent: u32,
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
pub unsafe fn stricmp_19(mut a: *const libc::c_char, mut b: *const libc::c_char) -> i32 {
    if ((a).is_null()) || ((b).is_null()) {
        return if ((a) == (b)) { 0 } else { 1 };
    }
    'loop_: while (((*a) as i32) != (('\0' as libc::c_char) as i32))
        && (((*b) as i32) != (('\0' as libc::c_char) as i32))
    {
        let mut ca: libc::c_char = (*a);
        let mut cb: libc::c_char = (*b);
        if ((ca as i32) >= (('A' as libc::c_char) as i32))
            && ((ca as i32) <= (('Z' as libc::c_char) as i32))
        {
            ca = (((ca as i32) + (32)) as libc::c_char);
        }
        if ((cb as i32) >= (('A' as libc::c_char) as i32))
            && ((cb as i32) <= (('Z' as libc::c_char) as i32))
        {
            cb = (((cb as i32) + (32)) as libc::c_char);
        }
        if ((ca as i32) != (cb as i32)) {
            return (((ca as u8) as i32) - ((cb as u8) as i32));
        }
        a.postfix_inc();
        b.postfix_inc();
    }
    return ((((*a) as u8) as i32) - (((*b) as u8) as i32));
}
static mut PRECISION_20: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { (((1) << (16)) as u32) });
pub unsafe fn operator_mul_21(mut lvalue: i32, rvalue: *const fixed) -> i32 {
    return {
        let mut __tmp_0: fixed = <fixed>::zero_init();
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
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(i32, construct_1, value)]
#[cpp_into(u32, to_u32)]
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
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_20)) as u64),
            ))
            .wrapping_div(((denominator as u32) as u64))) as u32);
        }
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (((((*this).Raw as u64).wrapping_add(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_20)) >> (1)) as u64),
        ))
        .wrapping_div(((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_20)) as u64)))
            as u32);
    }
    pub unsafe fn operator_mul_assign(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        (*this).Raw = (((((*this).Raw as u64).wrapping_mul(((*rvalue).Raw as u64)))
            .wrapping_div(((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_20)) as u64)))
            as u32);
        return &mut (*this);
    }
    pub unsafe fn operator_mul(this: *const Self, rvalue: *const fixed) -> fixed {
        return (*(unsafe { fixed::operator_mul_assign(&mut (*this), rvalue) }));
    }
}
impl DefaultConstructibleUnsafe for fixed {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Raw).write(0_u32);
    }
}
impl Default for fixed {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: fixed = <fixed>::zero_init();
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
    CopyConstructibleUnsafe,
    MovableUnsafe,
    Default,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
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
}
impl CopyAssignableUnsafe for CCPtr_BulletTypeClass_ {
    unsafe fn copy_assign(
        this: *mut Self,
        rvalue: *const CCPtr_BulletTypeClass_,
    ) -> *mut CCPtr_BulletTypeClass_ {
        (*this).Ptr = (*rvalue).Ptr;
        return &mut (*this);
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
pub static mut AdjacentCell_34: std::cell::LazyCell<[i16; 8]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
pub static mut AdjacentCoord_35: std::cell::LazyCell<[u32; 8]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
pub static mut Facing32Table_36: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
pub unsafe fn Dir_To_32_37(mut facing: u8) -> i32 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Facing32Table_36))[(facing) as usize]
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
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut AdjacentCoord_35))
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
        + ((*std::cell::LazyCell::force_mut(&mut *&raw mut AdjacentCell_34))[(dir) as usize]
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RandomPickCalls_49)).postfix_inc();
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
pub unsafe fn Move_Point_53(x: *mut i16, y: *mut i16, mut dir: u8, mut distance: u16) {
    distance = distance;
    {
        let __tmp_1 = (unsafe {
            calcx_51(
                ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _cos_table_56))
                    .offset((dir) as isize)) as i16),
                (distance as i16),
            )
        });
        (*x) = (((*x) as i32) + __tmp_1) as i16
    };
    {
        let __tmp_2 = (unsafe {
            calcy_52(
                ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _sin_table_57))
                    .offset((dir) as isize)) as i16),
                (distance as i16),
            )
        });
        (*y) = (((*y) as i32) + __tmp_2) as i16
    };
}
static mut CosTable_54: std::cell::LazyCell<[u8; 256]> = std::cell::LazyCell::new(|| unsafe {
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
static mut SinTable_55: std::cell::LazyCell<[u8; 256]> = std::cell::LazyCell::new(|| unsafe {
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
static mut _cos_table_56: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe {
        ((&(*std::cell::LazyCell::force_mut(&mut *&raw mut CosTable_54))[(0) as usize] as *const u8)
            as *const u8 as *mut libc::c_char)
            .cast_const()
    });
static mut _sin_table_57: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe {
        ((&(*std::cell::LazyCell::force_mut(&mut *&raw mut SinTable_55))[(0) as usize] as *const u8)
            as *const u8 as *mut libc::c_char)
            .cast_const()
    });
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
pub static mut Pixel2Lepton_62: std::cell::LazyCell<[u8; 24]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            0_u8, 11_u8, 21_u8, 32_u8, 43_u8, 53_u8, 64_u8, 75_u8, 85_u8, 96_u8, 107_u8, 117_u8,
            128_u8, 139_u8, 149_u8, 160_u8, 171_u8, 181_u8, 192_u8, 203_u8, 213_u8, 224_u8, 235_u8,
            245_u8,
        ]
    });
pub unsafe fn Coord_Spillage_List_63(mut coord: u32, mut maxsize: i32) -> *const i16 {
    let mut index: i32 = 0;
    let mut x: i32 = 0_i32;
    let mut y: i32 = 0_i32;
    if ((maxsize) > ((24) * (2))) {
        return (&(*std::cell::LazyCell::force_mut(&mut *&raw mut _gigundo_67))[(0) as usize]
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_65))
            [(index.postfix_inc()) as usize] = 0_i16;
        if ((left) < (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_65))
                [(index.postfix_inc()) as usize] = (-1_i32 as i16);
        }
        if ((right) >= (24)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_65))
                [(index.postfix_inc()) as usize] = 1_i16;
        }
        if ((top) < (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_65))
                [(index.postfix_inc()) as usize] = (-128_i32 as i16);
        }
        if ((bottom) >= (24)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_65))
                [(index.postfix_inc()) as usize] = 128_i16;
        }
        if ((left) < (0)) && ((top) < (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_65))
                [(index.postfix_inc()) as usize] = (-((128) + (1)) as i16);
        }
        if ((right) >= (24)) && ((bottom) >= (24)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_65))
                [(index.postfix_inc()) as usize] = (((128) + (1)) as i16);
        }
        if ((left) < (0)) && ((bottom) >= (24)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_65))
                [(index.postfix_inc()) as usize] = (((128) - (1)) as i16);
        }
        if ((right) >= (24)) && ((top) < (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_65))
                [(index.postfix_inc()) as usize] = (-((128) - (1)) as i16);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_65))[(index) as usize] = 32767_i16;
        return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_65))[(0) as usize]
            as *mut i16)
            .cast_const();
    }
    let mut posval: i32 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Pixel2Lepton_62))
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
    return (&(*std::cell::LazyCell::force_mut(&mut *&raw mut _MoveSpillage_64))
        [((*std::cell::LazyCell::force_mut(&mut *&raw mut _SpillTable_66))[(index) as usize])
            as usize][(0) as usize] as *const i16);
}
static mut _MoveSpillage_64: std::cell::LazyCell<[[i16; 5]; 9]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
static mut _manual_65: std::cell::LazyCell<[i16; 10]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16; 10] });
static mut _SpillTable_66: std::cell::LazyCell<[i8; 16]> = std::cell::LazyCell::new(|| unsafe {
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
});
static mut _gigundo_67: std::cell::LazyCell<[i16; 26]> = std::cell::LazyCell::new(|| unsafe {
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
});
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct RulesStub {
    pub HomingScatter: i32,
    pub BallisticScatter: i32,
    pub Gravity: i32,
    pub AtomDamage: i32,
    pub DropZoneRadius: i32,
}
impl DefaultConstructibleUnsafe for RulesStub {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).HomingScatter).write(0);
        (&raw mut (*this).BallisticScatter).write(0);
        (&raw mut (*this).Gravity).write(0);
        (&raw mut (*this).AtomDamage).write(0);
        (&raw mut (*this).DropZoneRadius).write(0);
    }
}
impl Default for RulesStub {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RulesStub = <RulesStub>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SessionStub {
    pub Type: GameEnum,
}
impl DefaultConstructibleUnsafe for SessionStub {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(GameEnum_GAME_NORMAL);
    }
}
impl Default for SessionStub {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SessionStub = <SessionStub>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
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
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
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
impl DefaultConstructibleUnsafe for AbstractTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ID).write(0);
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_NONE);
    }
}
impl Default for AbstractTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AbstractTypeClass = <AbstractTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, CopyableUnsafe)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct ObjectTypeClass {
    pub GraphicName: [libc::c_char; 16],
    pub IsFootprint: u32,
    pub IsSentient: u32,
    pub ImageData: *const ::libc::c_void,
    pub FixupCoord: u32,
}
impl ObjectTypeClass {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).GraphicName).write([0; 16]);
        (&raw mut (*this).IsFootprint).write(0_u32);
        (&raw mut (*this).IsSentient).write(0_u32);
        (&raw mut (*this).ImageData).write(std::ptr::null());
        (&raw mut (*this).FixupCoord).write(0_u32);
        (*this).GraphicName[(0) as usize] = ('\0' as libc::c_char);
    }
    pub unsafe fn Get_Image_Data(this: *const Self) -> *const ::libc::c_void {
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
impl DefaultConstructibleUnsafe for ObjectTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).GraphicName).write([0; 16]);
        (&raw mut (*this).IsFootprint).write(0_u32);
        (&raw mut (*this).IsSentient).write(0_u32);
        (&raw mut (*this).ImageData).write(std::ptr::null());
        (&raw mut (*this).FixupCoord).write(0_u32);
        (*this).GraphicName[(0) as usize] = ('\0' as libc::c_char);
    }
}
impl DestructibleUnsafe for ObjectTypeClass {
    unsafe fn destroy(this: *mut Self) {}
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
pub struct TechnoTypeClass {}
impl TechnoTypeClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {}
}
impl DefaultConstructibleUnsafe for TechnoTypeClass {
    unsafe fn default_constructor(this: *mut Self) {}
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
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct InfantryTypeClass {
    pub IsDog: u32,
    pub Speed: SpeedType,
}
impl DefaultConstructibleUnsafe for InfantryTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsDog).write(0_u32);
        (&raw mut (*this).Speed).write(SpeedType_SPEED_NONE);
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
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct BuildingTypeClass {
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
impl DefaultConstructibleUnsafe for BuildingTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).WidthVal).write(0);
        (&raw mut (*this).HeightVal).write(0);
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
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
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
impl DefaultConstructibleUnsafe for BulletTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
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
pub struct AnimTypeClass {
    pub Type: AnimType,
}
impl AnimTypeClass {
    pub unsafe fn Get_Image_Data(this: *const Self) -> *const ::libc::c_void {
        return ((*this).ImageData);
    }
}
impl DefaultConstructibleUnsafe for AnimTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(AnimType_ANIM_NONE);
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
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct OverlayTypeClass {
    pub IsHigh: u32,
    pub Type: OverlayType,
}
impl DefaultConstructibleUnsafe for OverlayTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsHigh).write(0_u32);
        (&raw mut (*this).Type).write(OverlayType_OVERLAY_NONE);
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
    pub IsHuman: u32,
    pub IsGPSActive: u32,
    pub IsVisionary: u32,
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).IsHuman).write(0_u32);
        (&raw mut (*this).IsGPSActive).write(0_u32);
        (&raw mut (*this).IsVisionary).write(0_u32);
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
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(u8, construct_1, value)]
#[cpp_from(NoInitClass, construct_2, ptr)]
#[cpp_into(u8, to_u8)]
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
impl DefaultConstructibleUnsafe for FacingClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).CurrentFacing).write((anon_16_DIR_N as u8));
        (&raw mut (*this).DesiredFacing).write((anon_16_DIR_N as u8));
    }
}
impl Default for FacingClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FacingClass = <FacingClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
impl DefaultConstructibleUnsafe for CellClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Overlay).write(OverlayType_OVERLAY_NONE);
        (&raw mut (*this).OverlayData).write(0_u8);
        (&raw mut (*this).Land).write(LandType_LAND_CLEAR);
        (&raw mut (*this).OverrideLand).write(LandType_LAND_NONE);
        (&raw mut (*this).IsVisible).write(false);
        (&raw mut (*this).BridgeHere).write(false);
        (&raw mut (*this).BuildingHere).write(false);
        (&raw mut (*this).TechnoFixture).write(std::ptr::null_mut());
        (&raw mut (*this).ThreatAdjustCalls).write(0);
        (&raw mut (*this).LastThreat).write(0);
        (&raw mut (*this).LastThreatHouse).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).TiberiumLevel).write(0);
        (&raw mut (*this).ReduceTiberiumCalls).write(0);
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
impl DefaultConstructibleUnsafe for RadarClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).RadarActive).write(false);
        (&raw mut (*this).RadarActivateCalls).write(0);
        (&raw mut (*this).FlagToRedrawCalls).write(0);
        (&raw mut (*this).LastFlagComplete).write(false);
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DisplayClass {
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
        x: *mut i32,
        y: *mut i32,
    ) -> bool {
        (*this).CoordToPixelCalls.postfix_inc();
        (*x) = (*this).PixelX;
        (*y) = (*this).PixelY;
        return ((*this).CoordToPixelResult);
    }
}
impl DefaultConstructibleUnsafe for DisplayClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).MapCellCalls).write(0);
        (&raw mut (*this).LastMapCell).write(0_i16);
        (&raw mut (*this).RefreshCalls).write(0);
        (&raw mut (*this).LastRefreshCell).write(0_i16);
        (&raw mut (*this).RemoveCalls).write(0);
        (&raw mut (*this).LastRemoveObj).write(std::ptr::null());
        (&raw mut (*this).LastRemoveLayer).write(LayerType_LAYER_NONE);
        (&raw mut (*this).SubmitCalls).write(0);
        (&raw mut (*this).LastSubmitObj).write(std::ptr::null());
        (&raw mut (*this).LastSubmitLayer).write(LayerType_LAYER_NONE);
        (&raw mut (*this).CoordToPixelResult).write(true);
        (&raw mut (*this).PixelX).write(0);
        (&raw mut (*this).PixelY).write(0);
        (&raw mut (*this).CoordToPixelCalls).write(0);
    }
}
impl Default for DisplayClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DisplayClass = <DisplayClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MapClass {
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
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubMapCells_76))
            [((((unsafe { Coord_Cell_47(coord) }) as u16) as i32) & (16383)) as usize]);
    }
    pub unsafe fn operator_index_3(this: *const Self, mut coord: u32) -> *const CellClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut StubMapCells_76))
            [((((unsafe { Coord_Cell_47(coord) }) as u16) as i32) & (16383)) as usize]);
    }
    pub unsafe fn operator_index_4(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubMapCells_76))
            [(((cell as u16) as i32) & (16383)) as usize]);
    }
    pub unsafe fn operator_index_5(this: *const Self, mut cell: i16) -> *const CellClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut StubMapCells_76))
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
impl DefaultConstructibleUnsafe for MapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).NearbyResult).write(0_i16);
        (&raw mut (*this).NearbyCalls).write(0);
        (&raw mut (*this).LastNearbyCell).write(0_i16);
        (&raw mut (*this).SightCalls).write(0);
        (&raw mut (*this).ClosestResult).write(0_u32);
        (&raw mut (*this).ClosestCalls).write(0);
        (&raw mut (*this).PlaceDownCalls).write(0);
        (&raw mut (*this).PickUpCalls).write(0);
        (&raw mut (*this).OverlapUpCalls).write(0);
        (&raw mut (*this).OverlapDownCalls).write(0);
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
                            'loop_: while ((j) < ((*this).CountVal)) {
                                'for_body: {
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
impl DefaultConstructibleUnsafe for LogicStub {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write(std::array::from_fn::<_, 64, _>(|_| Default::default()));
        (&raw mut (*this).CountVal).write(0);
        (&raw mut (*this).SubmitCalls).write(0);
        (&raw mut (*this).DeleteCalls).write(0);
    }
}
impl Default for LogicStub {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: LogicStub = <LogicStub>::zero_init();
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
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
#[cpp_from(NoInitClass, construct_1, ptr)]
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
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).IsRecentlyCreated).write(0_u32);
    }
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).ID).write(0);
        (&raw mut (*this).Coord).write(0_u32);
        (&raw mut (*this).Height).write(0);
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).IsRecentlyCreated).write(0_u32);
    }
    pub unsafe fn Name(this: *const Self) -> *const libc::c_char {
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
                (unsafe { AbstractClass::Center_Coord(this) }),
                (unsafe { AbstractClass::Target_Coord(&raw const (*object)) }),
            )
        });
    }
    pub unsafe fn Direction_11(this: *const Self, mut coord: u32) -> u8 {
        return (unsafe { Direction_42((unsafe { AbstractClass::Center_Coord(this) }), coord) });
    }
    pub unsafe fn Direction_12(this: *const Self, mut target: i32) -> u8 {
        return (unsafe {
            Direction_42(
                (unsafe { AbstractClass::Center_Coord(this) }),
                (unsafe { As_Coord_75(target) }),
            )
        });
    }
    pub unsafe fn Direction_13(this: *const Self, mut cell: i16) -> u8 {
        return (unsafe {
            Direction_43(
                (unsafe { Coord_Cell_47((unsafe { AbstractClass::Center_Coord(this) })) }),
                cell,
            )
        });
    }
    pub unsafe fn Distance_15(this: *const Self, mut coord: u32) -> i32 {
        return (unsafe { Distance_48((unsafe { AbstractClass::Center_Coord(this) }), coord) });
    }
    pub unsafe fn Distance_16(this: *const Self, mut object: *const AbstractClass) -> i32 {
        return (unsafe {
            Distance_48(
                (unsafe { AbstractClass::Center_Coord(this) }),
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
}
impl DestructibleUnsafe for AbstractClass {
    unsafe fn destroy(this: *mut Self) {}
}
pub type anon_83 = u32;
pub const anon_83_FLIGHT_LEVEL: anon_83 = 256;
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    CopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct ObjectClass {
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
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).StubTypeObj);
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
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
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
    pub unsafe fn Get_Image_Data(this: *const Self) -> *const ::libc::c_void {
        return (unsafe {
            ObjectTypeClass::Get_Image_Data(&raw const (*(unsafe { ObjectClass::Class_Of(this) })))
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
            let _coord2: u32 = (unsafe { ObjectClass::Center_Coord(this) });
            Coord_Add_32(_coord1, _coord2)
        });
    }
    pub unsafe fn Center_Coord(this: *const Self) -> u32 {
        return ((*this).Coord);
    }
    pub unsafe fn Render_Coord(this: *const Self) -> u32 {
        return (unsafe { ObjectClass::Center_Coord(this) });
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
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_69))
            && (!((*this).IsInLimbo != 0))
        {
            (unsafe { ObjectClass::Unselect_All_Players(this) });
            (unsafe { ObjectClass::Detach_All(this, true) });
            (unsafe { ObjectClass::Mark(this, MarkType_MARK_UP) });
            (unsafe {
                let _object: *const ObjectClass = (this).cast_const();
                let _layer: LayerType =
                    (unsafe { ObjectClass::In_Which_Layer((this).cast_const()) });
                DisplayClass::Remove(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_81)),
                    _object,
                    _layer,
                )
            });
            if ((*(unsafe { ObjectClass::Class_Of((this).cast_const()) })).IsSentient != 0) {
                (unsafe {
                    LogicStub::Delete(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_82)),
                        this,
                    )
                });
            }
            (unsafe { ObjectClass::Hidden(this) });
            (*this).IsInLimbo = (true as u32);
            (*this).IsToDisplay = (false as u32);
            return (true);
        }
        return (false);
    }
    pub unsafe fn Unlimbo(this: *mut Self, mut coord: u32, mut facing: u8) -> bool {
        (*this).UnlimboCalls.postfix_inc();
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_69))
            && ((*this).IsInLimbo != 0))
            && (!((*this).IsDown != 0))
        {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_70)) != 0)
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
                if (unsafe { ObjectClass::Mark(this, MarkType_MARK_DOWN) }) {
                    if ((*this).IsActive != 0) {
                        if (((unsafe { ObjectClass::In_Which_Layer((this).cast_const()) }) as i32)
                            != (LayerType_LAYER_NONE as i32))
                        {
                            (unsafe {
                                let _object: *const ObjectClass = (this).cast_const();
                                let _layer: LayerType =
                                    (unsafe { ObjectClass::In_Which_Layer((this).cast_const()) });
                                DisplayClass::Submit(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_81,
                                    )),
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
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Logic_82,
                                    )),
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
        let mut coord: u32 = (unsafe { ObjectClass::Render_Coord(this) });
        if (((forced) || ((*this).IsToDisplay != 0)) && ((*this).IsDown != 0))
            && (!((*this).IsInLimbo != 0))
        {
            (*this).IsToDisplay = (false as u32);
            if (unsafe {
                DisplayClass::Coord_To_Pixel(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_81)),
                    coord,
                    &mut x,
                    &mut y,
                )
            }) {
                (unsafe { ObjectClass::Draw_It(this, x, y, WindowNumberType_WINDOW_TACTICAL) });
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
                (unsafe { ObjectClass::Per_Cell_Process(this, PCPType_PCP_END) });
                (unsafe { Shorten_Attached_Anims_84(this) });
            }
            if ((*this).IsAnimAttached != 0) {
                (*this).Riser -= 1;
                (*this).Riser = (unsafe { max_18((*this).Riser, -3_i32) });
            } else {
                (*this).Riser -= (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_71)).Gravity;
                (*this).Riser = (unsafe { max_18((*this).Riser, -100_i32) });
            }
            if ((layer as i32)
                != ((unsafe { ObjectClass::In_Which_Layer((this).cast_const()) }) as i32))
            {
                (unsafe {
                    DisplayClass::Remove(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_81)),
                        (this).cast_const(),
                        layer,
                    )
                });
                (unsafe {
                    let _object: *const ObjectClass = (this).cast_const();
                    let _layer: LayerType =
                        (unsafe { ObjectClass::In_Which_Layer((this).cast_const()) });
                    DisplayClass::Submit(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_81)),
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
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_81)),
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
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_81)),
                                _cell,
                                _object,
                            )
                        });
                    }
                }
            }
        }
    }
}
impl DestructibleUnsafe for ObjectClass {
    unsafe fn destroy(this: *mut Self) {
        DestructibleUnsafe::destroy(&raw mut (*this).StubTypeObj);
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
pub struct TechnoClass {
    pub House: *mut HouseClass,
    pub Type: *mut TechnoTypeClass,
    pub RiskValue: i32,
}
impl TechnoClass {
    pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).Type).write(std::ptr::null_mut());
        (&raw mut (*this).RiskValue).write(0);
    }
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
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
impl DefaultConstructibleUnsafe for TechnoClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).Type).write(std::ptr::null_mut());
        (&raw mut (*this).RiskValue).write(0);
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
impl ObjectClass {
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
                    (unsafe { ObjectClass::Mark_For_Redraw(this) });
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
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_81)),
                                _cell,
                                _object,
                            )
                        });
                    }
                    (unsafe { ObjectClass::Mark_For_Redraw(this) });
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
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_81)),
                                _cell,
                                _object,
                            )
                        });
                    }
                    (unsafe { ObjectClass::Mark_For_Redraw(this) });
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
                    && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_72)).Type as i32)
                        == (GameEnum_GAME_NORMAL as i32)))
                    && (((unsafe { ObjectClass::In_Which_Layer((this).cast_const()) }) as i32)
                        == (LayerType_LAYER_GROUND as i32))
                {
                    (unsafe {
                        CellClass::Adjust_Threat(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_4(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_81,
                                    )),
                                    cell,
                                )
                            })),
                            house,
                            threat,
                        )
                    });
                }
                (*this).IsDown = (true as u32);
                (unsafe { ObjectClass::Mark_For_Redraw(this) });
                return (true);
            }
            if ((mark as i32) == (MarkType_MARK_UP as i32)) && ((*this).IsDown != 0) {
                if ((!(tech).is_null())
                    && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_72)).Type as i32)
                        == (GameEnum_GAME_NORMAL as i32)))
                    && (((unsafe { ObjectClass::In_Which_Layer((this).cast_const()) }) as i32)
                        == (LayerType_LAYER_GROUND as i32))
                {
                    (unsafe {
                        CellClass::Adjust_Threat(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_4(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_81,
                                    )),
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
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_81)),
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
pub struct InfantryClass {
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
    pub unsafe fn operator_delete(mut ptr: *mut ::libc::c_void) {
        if !(ptr).is_null() {
            (*(ptr as *mut InfantryClass)).DeletedCount.postfix_inc();
        }
    }
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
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
impl DefaultConstructibleUnsafe for InfantryClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).PrimaryFacing);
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
pub struct AircraftClass {
    pub LayerResult: LayerType,
}
impl AircraftClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).LayerResult).write(LayerType_LAYER_TOP);
    }
    pub unsafe fn In_Which_Layer(this: *const Self) -> LayerType {
        return ((*this).LayerResult);
    }
}
impl DefaultConstructibleUnsafe for AircraftClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).LayerResult).write(LayerType_LAYER_TOP);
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
pub struct VesselClass {}
impl VesselClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {}
}
impl DefaultConstructibleUnsafe for VesselClass {
    unsafe fn default_constructor(this: *mut Self) {}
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
pub struct BuildingClass {
    pub Class: *mut BuildingTypeClass,
    pub StructId: i32,
}
impl BuildingClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).StructId).write(-1_i32);
    }
    pub unsafe fn operator_eq(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).StructId) == (rvalue));
    }
}
impl DefaultConstructibleUnsafe for BuildingClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).StructId).write(-1_i32);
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
pub struct UnitClass {}
impl DefaultConstructibleUnsafe for UnitClass {
    unsafe fn default_constructor(this: *mut Self) {}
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
impl AbstractClass {
    pub unsafe fn Distance_14(this: *const Self, mut target: i32) -> i32 {
        let mut obj: *mut BuildingClass = (unsafe { As_Building_86(target, true) });
        let mut dist: i32 =
            (unsafe { AbstractClass::Distance_15(this, (unsafe { As_Coord_75(target) })) });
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
pub type ImpactType = u8;
pub const ImpactType_IMPACT_NONE: ImpactType = 0;
pub const ImpactType_IMPACT_NORMAL: ImpactType = 1;
pub const ImpactType_IMPACT_EDGE: ImpactType = 2;
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
#[cpp_from(NoInitClass, construct_1, ptr)]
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
            let mut _rvalue: fixed = <fixed>::zero_init();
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
impl DefaultConstructibleUnsafe for FlyClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).SpeedAccum).write(0_u32);
        (&raw mut (*this).SpeedAdd).write(MPHType_MPH_IMMOBILE);
    }
}
impl DestructibleUnsafe for FlyClass {
    unsafe fn destroy(this: *mut Self) {}
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
#[cpp_from(NoInitClass, construct_1, ptr)]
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
impl DefaultConstructibleUnsafe for FuseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Timer).write(0_u8);
        (&raw mut (*this).Arming).write(0_u8);
        (&raw mut (*this).HeadTo).write(0_u32);
        (&raw mut (*this).Proximity).write(0_i16);
    }
}
impl DestructibleUnsafe for FuseClass {
    unsafe fn destroy(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AnimPoolClass {
    pub AllocateCalls: i32,
    pub FreeCalls: i32,
    pub FreeAllCalls: i32,
}
impl DefaultConstructibleUnsafe for AnimPoolClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).AllocateCalls).write(0);
        (&raw mut (*this).FreeCalls).write(0);
        (&raw mut (*this).FreeAllCalls).write(0);
    }
}
impl Default for AnimPoolClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AnimPoolClass = <AnimPoolClass>::zero_init();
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
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    CopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct AnimClass {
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
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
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
    pub unsafe fn operator_delete(mut ptr: *mut ::libc::c_void) {
        if !(ptr).is_null() {
            (*(ptr as *mut AnimClass)).DeletedCount.postfix_inc();
        }
        (unsafe {
            AnimPoolClass::Free(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_103)),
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut DoAtomDamageCalls_104)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LastAtomHouse_105)) = ownerhouse;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LastAtomCell_106)) = cell;
    }
}
impl DestructibleUnsafe for AnimClass {
    unsafe fn destroy(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BulletPoolClass {
    pub AllocateCalls: i32,
    pub FreeCalls: i32,
    pub FreeAllCalls: i32,
}
impl DefaultConstructibleUnsafe for BulletPoolClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).AllocateCalls).write(0);
        (&raw mut (*this).FreeCalls).write(0);
        (&raw mut (*this).FreeAllCalls).write(0);
    }
}
impl Default for BulletPoolClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BulletPoolClass = <BulletPoolClass>::zero_init();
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
pub struct BulletTypeHeap {}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    CopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
#[cpp_into(BulletType, to_BulletType)]
pub struct BulletClass {
    pub Class: CCPtr_BulletTypeClass_,
    Payback: *mut TechnoClass,
    PrimaryFacing: FacingClass,
    pub IsInaccurate: u32,
    IsToAnimate: u32,
    IsLocked: u32,
    TarCom: i32,
    MaxSpeed: i32,
    Warhead: WarheadType,
    SaveLoadPadding: [u8; 32],
}
impl BulletClass {
    pub unsafe fn operator_new_2(
        mut _a0: usize,
        mut ptr: *mut ::libc::c_void,
    ) -> *mut ::libc::c_void {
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
        (&raw mut (*this).Class).write(
            (unsafe {
                BulletTypeHeap::Ptr(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut BulletTypes_108)),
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
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        CCPtr_BulletTypeClass_::construct_1(&raw mut (*this).Class, x);
        (&raw mut (*this).Payback).write(std::ptr::null_mut());
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).PrimaryFacing);
        (&raw mut (*this).IsInaccurate).write(0_u32);
        (&raw mut (*this).IsToAnimate).write(0_u32);
        (&raw mut (*this).IsLocked).write(0_u32);
        (&raw mut (*this).TarCom).write(0_i32);
        (&raw mut (*this).MaxSpeed).write(0_i32);
        (&raw mut (*this).Warhead).write((0 as libc::c_char));
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);
    }
    pub unsafe fn to_BulletType(this: *const Self) -> BulletType {
        return (*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .Type;
    }
}
static mut _list_113: std::cell::LazyCell<[i16; 19]> = std::cell::LazyCell::new(|| unsafe {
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
});
static mut _list_114: std::cell::LazyCell<[i16; 25]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16; 25] });
impl BulletClass {}
impl DestructibleUnsafe for BulletClass {
    unsafe fn destroy(this: *mut Self) {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_69)) {
            if ((!(((*this).Payback).is_null()))
                && (((unsafe { AbstractClass::What_Am_I(&raw const (*(*this).Payback)) }) as i32)
                    == (RTTIType_RTTI_INFANTRY as i32)))
                && ((*(*((*this).Payback as *mut InfantryClass)).Class).IsDog != 0)
            {
                let dog: *mut InfantryClass = ((*this).Payback as *mut InfantryClass);
                if !(dog).is_null() {
                    let unlimbo: bool = false;
                    let dogface: u8 =
                        (unsafe { FacingClass::to_u8(&raw const (*dog).PrimaryFacing) });
                    let newcoord: u32 = (*this).Coord;
                    if (((unsafe {
                        ObjectClass::Can_Enter_Cell(this, (newcoord as i16), FacingType_FACING_NONE)
                    }) as i32)
                        != (MoveType_MOVE_OK as i32))
                    {
                        newcoord = ((unsafe {
                            MapClass::Nearby_Location(
                                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_81)),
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
                        let i: i32 = -1_i32;
                        'loop_: while ((i) < (8)) {
                            'for_body: {
                                if ((i) != (-1_i32)) {
                                    newcoord = (unsafe {
                                        Adjacent_Cell_44((*this).Coord, ((i) as FacingType))
                                    });
                                }
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_70))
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
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut ScenarioInit_70,
                                    ))
                                    .postfix_dec();
                                    unlimbo = true;
                                    break 'loop_;
                                }
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_70))
                                    .postfix_dec();
                            }
                            i.postfix_inc();
                        }
                    }
                    (*this).Payback = std::ptr::null_mut();
                    if !(unlimbo) {
                        {
                            let __p = dog;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                }
            }
            (unsafe { ObjectClass::Limbo(this) });
        }
        (unsafe {
            CCPtr_BulletTypeClass_::operator_assign_10(&raw mut (*this).Class, std::ptr::null_mut())
        });
        (*this).Payback = std::ptr::null_mut();
    }
}
impl BulletClass {
    pub unsafe fn operator_new_1(mut _a0: usize) -> *mut ::libc::c_void {
        let mut ptr: *mut ::libc::c_void = (unsafe {
            BulletPoolClass::Allocate(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_107)),
            )
        });
        if !(ptr).is_null() {
            (unsafe { AbstractClass::Set_Active(&raw mut (*(ptr as *mut BulletClass))) });
        }
        return (ptr);
    }
}
impl BulletClass {
    pub unsafe fn operator_delete(mut ptr: *mut ::libc::c_void) {
        if !(ptr).is_null() {
            (*(ptr as *mut BulletClass)).IsActive = (false as u32);
        }
        (unsafe {
            BulletPoolClass::Free(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_107)),
                (ptr as *mut BulletClass),
            )
        });
    }
}
impl BulletClass {
    unsafe fn Occupy_List(&self, _a0: bool) -> *const i16 {
        ();
        ();
        if ((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) })).IsGigundo
            != 0)
        {
            return ((*std::cell::LazyCell::force_mut(&mut *&raw mut _list_113)).as_mut_ptr())
                .cast_const();
        }
        if ((self.Height) > (0)) {
            let ptr: *const i16 = (unsafe { Coord_Spillage_List_63(self.Coord, 5) });
            let index: i32 = 0;
            let cell1: i16 = (unsafe { Coord_Cell_47(self.Coord) });
            'loop_: while (((*ptr.offset((index) as isize)) as i32) != (32767)) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _list_114))[(index) as usize] =
                    (*ptr.offset((index) as isize));
                index.postfix_inc();
            }
            let coord: u32 = (unsafe {
                let _start: u32 = self.Coord;
                let _distance: u16 = (self.Height as u16);
                Coord_Move_58(_start, (anon_16_DIR_N as u8), _distance)
            });
            let cell2: i16 = (unsafe { Coord_Cell_47(coord) });
            ptr = (unsafe { Coord_Spillage_List_63(coord, 5) });
            'loop_: while (((*ptr) as i32) != (32767)) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _list_114))
                    [(index.postfix_inc()) as usize] =
                    ((((*ptr) as i32) + ((cell2 as i32) - (cell1 as i32))) as i16);
                ptr.postfix_inc();
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _list_114))[(index) as usize] =
                32767_i16;
            return ((*std::cell::LazyCell::force_mut(&mut *&raw mut _list_114)).as_mut_ptr())
                .cast_const();
        }
        return (unsafe { Coord_Spillage_List_63(self.Coord, 10) });
    }
}
impl BulletClass {
    unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        ();
        ();
        if (unsafe { ObjectClass::Mark((self as *mut BulletClass), mark) }) {
            if !((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) }))
                .IsInvisible
                != 0)
            {
                (unsafe {
                    let _cell: i16 = (unsafe { Coord_Cell_47(self.Coord) });
                    let _list: *const i16 = (unsafe { self.Occupy_List(false) });
                    DisplayClass::Refresh_Cells(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_81)),
                        _cell,
                        _list,
                    )
                });
            }
            return (true);
        }
        return (false);
    }
}
impl BulletClass {
    unsafe fn AI(&mut self) {
        ();
        ();
        let coord: u32 = 0_u32;
        (unsafe { ObjectClass::AI((self as *mut BulletClass)) });
        if !(self.IsActive != 0) {
            return;
        }
        let forced: bool = false;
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
        if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_68)) & (1)) != 0)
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
                        let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                        AnimClass::construct_2(
                            __p,
                            AnimType_ANIM_FBALL_FADE,
                            coord,
                            1_u8,
                            (1 as libc::c_char),
                        );
                        __p
                    };
                } else {
                    {
                        let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                        AnimClass::construct_2(
                            __p,
                            AnimType_ANIM_SMOKE_PUFF,
                            coord,
                            1_u8,
                            (1 as libc::c_char),
                        );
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
                    FlyClass::Physics((self as *mut BulletClass), &mut coord, _facing)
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
                        let reveal: bool = false;
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_72)).Type
                            as i32)
                            != (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                        {
                            if (((*self.Payback).House)
                                == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_73)))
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
                                RadarClass::Is_Radar_Active(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_81,
                                    )),
                                )
                            }) {
                                (unsafe {
                                    RadarClass::Radar_Activate(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_81,
                                        )),
                                        1,
                                    )
                                });
                            }
                            {
                                let cell: i16 = 0_i16;
                                'loop_: while ((cell as i32) < ((128) * (128))) {
                                    'for_body: {
                                        (unsafe {
                                            DisplayClass::Map_Cell(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_81,
                                                )),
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
                                RadarClass::Flag_To_Redraw(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_81,
                                    )),
                                    true,
                                )
                            });
                        }
                        (*(*self.Payback).House).IsGPSActive = (true as u32);
                        (*(*self.Payback).House).IsVisionary = (true as u32);
                    }
                    {
                        let __p = (self as *mut BulletClass);
                        if !__p.is_null() {
                            DestructibleUnsafe::destroy(__p);
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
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
                                    AbstractClass::As_Target(&raw const (*self.Payback))
                                });
                                AbstractClass::Distance_14((self as *mut BulletClass), _target)
                            }) > (3072))
                            {
                                {
                                    let __p = (self as *mut BulletClass);
                                    if !__p.is_null() {
                                        DestructibleUnsafe::destroy(__p);
                                        ::std::mem::drop(Box::from_raw(__p))
                                    }
                                };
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
                                FuseClass::Fuse_Checkup((self as *mut BulletClass), _newlocation)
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
                        {
                            let __p = (self as *mut BulletClass);
                            if !__p.is_null() {
                                DestructibleUnsafe::destroy(__p);
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                    break 'switch;
                }
            }
        };
    }
}
impl BulletClass {
    pub unsafe fn Shape_Number(this: *const Self) -> i32 {
        let mut shapenum: i32 = 0;
        if !((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .IsFaceless
            != 0)
        {
            shapenum = ((*std::cell::LazyCell::force_mut(&mut *&raw mut BodyShape_85))[(unsafe {
                Dir_To_32_37((unsafe { FacingClass::to_u8(&raw const (*this).PrimaryFacing) }))
            })
                as usize] as i32);
        }
        if (((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .Tumble)
            > (0))
        {
            shapenum += (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_68)) as i32)
                % ((*(unsafe {
                    CCPtr_BulletTypeClass_::operator_arrow(&raw const (*this).Class)
                }))
                .Tumble));
        }
        return (shapenum);
    }
}
impl BulletClass {
    unsafe fn Draw_It(&self, x: i32, y: i32, window: WindowNumberType) {
        ();
        ();
        if ((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) }))
            .IsInvisible
            != 0)
        {
            return;
        }
        let shapeptr: *const ::libc::c_void =
            (unsafe { ObjectClass::Get_Image_Data((self as *const BulletClass)) });
        if (shapeptr).is_null() {
            return;
        }
        let shapenum: i32 = (unsafe { BulletClass::Shape_Number((self as *const BulletClass)) });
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
                    let _object: *const ObjectClass = (self as *const BulletClass);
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
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut UnitShadow_78))
                            .as_mut_ptr() as *const ::libc::c_void),
                        (anon_16_DIR_N as u8),
                        256,
                        0,
                        0,
                    )
                });
            } else {
                (unsafe {
                    CC_Draw_Shape_111(
                        (self as *const BulletClass),
                        shapeptr,
                        shapenum,
                        x,
                        y,
                        window,
                        ((((512) | (32)) | (16)) | (256)),
                        std::ptr::null(),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut UnitShadow_78))
                            .as_mut_ptr() as *const ::libc::c_void),
                        (anon_16_DIR_N as u8),
                        256,
                        0,
                        0,
                    )
                });
            }
            y -= (unsafe { Lepton_To_Pixel_29((self.Height as u16)) });
        }
        let flags: i32 = 0;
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
                CC_Draw_Shape_111(
                    (self as *const BulletClass),
                    shapeptr,
                    shapenum,
                    x,
                    y,
                    window,
                    (((((flags) | (512)) | (32)) | (16)) | (256)),
                    std::ptr::null(),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut FadingShade_77)).as_mut_ptr()
                        as *const ::libc::c_void),
                    (anon_16_DIR_N as u8),
                    256,
                    0,
                    0,
                )
            });
        } else {
            (unsafe {
                CC_Draw_Shape_111(
                    (self as *const BulletClass),
                    shapeptr,
                    shapenum,
                    x,
                    y,
                    window,
                    (((flags) | (32)) | (16)),
                    std::ptr::null(),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut UnitShadow_78)).as_mut_ptr()
                        as *const ::libc::c_void),
                    (anon_16_DIR_N as u8),
                    256,
                    0,
                    0,
                )
            });
        }
    }
}
impl BulletClass {
    pub unsafe fn Init() {
        (unsafe {
            BulletPoolClass::Free_All(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_107)),
            )
        });
    }
}
impl BulletClass {
    unsafe fn Detach(&mut self, target: i32, all: bool) {
        ();
        ();
        let obj: *mut ObjectClass = (unsafe { As_Object_110(target, true) });
        if (!((self.Payback).is_null())) && ((obj) == (self.Payback)) {
            if (((unsafe { AbstractClass::What_Am_I(&raw const (*self.Payback)) }) as i32)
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
}
impl BulletClass {
    unsafe fn Unlimbo(&mut self, coord: u32, dir: u8) -> bool {
        ();
        ();
        if !((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) })).IsHigh
            != 0)
        {
            self.Height = 0;
        }
        if (unsafe {
            ObjectClass::Unlimbo((self as *mut BulletClass), coord, (anon_16_DIR_N as u8))
        }) {
            (unsafe {
                let _object: *const ObjectClass = (self as *mut BulletClass);
                let _layer: LayerType = (unsafe { self.In_Which_Layer() });
                DisplayClass::Remove(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_81)),
                    _object,
                    _layer,
                )
            });
            let tcoord: u32 = (unsafe { As_Coord_75(self.TarCom) });
            if (((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) })).ROT
                as i32)
                == (0))
                && (!((*(unsafe {
                    CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class)
                }))
                .IsDropping
                    != 0))
            {
                dir = (unsafe { AbstractClass::Direction_11((self as *mut BulletClass), tcoord) });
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
                    let scatterdist: i32 =
                        (((unsafe { Distance_48(coord, tcoord) }) / (16)) - (64));
                    scatterdist = (unsafe {
                        min_17(
                            scatterdist,
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_71)).HomingScatter,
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
                    let scatterdist: i32 =
                        (((unsafe { Distance_48(coord, tcoord) }) / (16)) - (64));
                    scatterdist = (unsafe {
                        min_17(
                            scatterdist,
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_71))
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
            let range: i32 = 255;
            if !((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) }))
                .IsDropping
                != 0)
            {
                range = (((unsafe { Distance_48(tcoord, self.Coord) }) / (self.MaxSpeed)) + (4));
            }
            let speed: i32 = self.MaxSpeed;
            if ((speed) == (MPHType_MPH_LIGHT_SPEED as i32)) {
                speed = (MPHType_MPH_IMMOBILE as i32);
            }
            if ((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) }))
                .IsArcing
                != 0)
            {
                speed = ((self.MaxSpeed)
                    + ((unsafe {
                        AbstractClass::Distance_15((self as *mut BulletClass), tcoord)
                    }) / (32)));
                speed = (unsafe { max_18(speed, 25) });
            }
            if !((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) }))
                .IsDropping
                != 0)
            {
                (unsafe {
                    FlyClass::Fly_Speed((self as *mut BulletClass), 255, ((speed) as MPHType))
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
                FuseClass::Arm_Fuse(
                    (self as *mut BulletClass),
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
                    AbstractClass::Distance_15((self as *mut BulletClass), tcoord)
                }) / (2))
                    / ((speed) + (1)))
                    * ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_71)).Gravity));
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
                    let anim: *mut AnimClass = {
                        let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                        AnimClass::construct_2(
                            __p,
                            AnimType_ANIM_PARA_BOMB,
                            (unsafe { self.Target_Coord() }),
                            0_u8,
                            (1 as libc::c_char),
                        );
                        __p
                    };
                    if !(anim).is_null() {
                        (unsafe {
                            AnimClass::Attach_To(&raw mut (*anim), (self as *mut BulletClass))
                        });
                    }
                }
            }
            (unsafe {
                let _object: *const ObjectClass = (self as *mut BulletClass);
                let _layer: LayerType = (unsafe { self.In_Which_Layer() });
                DisplayClass::Submit(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_81)),
                    _object,
                    _layer,
                )
            });
            self.PrimaryFacing = {
                let mut __v: FacingClass = <FacingClass>::zero_init();
                FacingClass::construct_1(&raw mut __v, dir);
                __v
            };
            return (true);
        }
        return (false);
    }
}
impl BulletClass {
    unsafe fn Target_Coord(&self) -> u32 {
        ();
        ();
        return (unsafe {
            let _coord1: u32 = (unsafe { XY_Coord_26(0_u16, (-self.Height as u16)) });
            let _coord2: u32 = self.Coord;
            Coord_Add_32(_coord1, _coord2)
        });
    }
}
impl BulletClass {
    unsafe fn Sort_Y(&self) -> u32 {
        ();
        ();
        return (unsafe {
            Coord_Move_58(self.Coord, (anon_16_DIR_S as u8), (((256) / (2)) as u16))
        });
    }
}
impl BulletClass {
    unsafe fn In_Which_Layer(&self) -> LayerType {
        if ((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) }))
            .IsSubSurface
            != 0)
        {
            return (LayerType_LAYER_SURFACE);
        }
        return (unsafe { ObjectClass::In_Which_Layer((self as *const BulletClass).cast_const()) });
    }
}
impl BulletClass {
    pub unsafe fn Is_Forced_To_Explode(this: *const Self, coord: *mut u32) -> bool {
        (*coord) = (*this).Coord;
        let mut cellptr: *const CellClass = (&mut (*(unsafe {
            MapClass::operator_index_2(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_81)),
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
                            &raw const (*(unsafe {
                                CellClass::Cell_Techno(&raw const (*cellptr), 0, 0)
                            })),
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
                AbstractClass::Distance_14(this, _target)
            }) < (128))
        {
            return (true);
        }
        return (false);
    }
}
impl BulletClass {
    pub unsafe fn Bullet_Explodes(this: *mut Self, mut forced: bool) {
        if (((!(((*this).Payback).is_null()))
            && (((unsafe { AbstractClass::What_Am_I(&raw const (*(*this).Payback)) }) as i32)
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
                && ((unsafe { FuseClass::Fuse_Target(this) }) != 0))
        {
            (*this).Coord = (unsafe { FuseClass::Fuse_Target(this) });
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
                AbstractClass::Distance_14(this, _target)
            }) < (128))
            {
                let mut object: *mut AircraftClass =
                    (unsafe { As_Aircraft_109((*this).TarCom, true) });
                let mut str: i32 = ((*this).Strength as i32);
                if !(object).is_null() {
                    (unsafe {
                        let _warhead: WarheadType = (*this).Warhead;
                        let _source: *mut TechnoClass = (*this).Payback;
                        ObjectClass::Take_Damage(
                            &raw mut (*object),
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
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_81)),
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
                            ObjectClass::Center_Coord(
                                &raw const (*(unsafe { As_Vessel_117((*this).TarCom, true) })),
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
                let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                AnimClass::construct_2(__p, anim, (*this).Coord, 0_u8, (1 as libc::c_char));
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
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_72)).Type as i32)
                != (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
            {
                if (((*(*this).Payback).House)
                    == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_73)))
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
                    RadarClass::Is_Radar_Active(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_81)),
                    )
                }) {
                    (unsafe {
                        RadarClass::Radar_Activate(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_81)),
                            1,
                        )
                    });
                }
                {
                    let mut cell: i16 = 0_i16;
                    'loop_: while ((cell as i32) < ((128) * (128))) {
                        'for_body: {
                            (unsafe {
                                DisplayClass::Map_Cell(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_81,
                                    )),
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
                    RadarClass::Flag_To_Redraw(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_81)),
                        true,
                    )
                });
            }
            (*(*(*this).Payback).House).IsGPSActive = (true as u32);
            (*(*(*this).Payback).House).IsVisionary = (true as u32);
        }
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
impl CCPtr_BulletTypeClass_ {
    pub unsafe fn construct_2(this: *mut Self, mut ptr: *mut BulletTypeClass) {
        (&raw mut (*this).Ptr).write(ptr);
    }
}
impl AnimClass {
    pub unsafe fn construct_2(
        this: *mut Self,
        mut animnum: AnimType,
        mut coord: u32,
        mut timedelay: u8,
        mut loop_: libc::c_char,
    ) {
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
}
pub static mut Frame_68: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut GameActive_69: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut ScenarioInit_70: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut RandomPickCalls_49: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Rule_71: std::cell::LazyCell<RulesStub> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: RulesStub = <RulesStub>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Session_72: std::cell::LazyCell<SessionStub> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: SessionStub = <SessionStub>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut PlayerPtr_73: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut Map_81: std::cell::LazyCell<MapClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: MapClass = <MapClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Logic_82: std::cell::LazyCell<LogicStub> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: LogicStub = <LogicStub>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut StubMapCells_76: std::cell::LazyCell<[CellClass; 16384]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16384, _>(|_| {
            let mut __v: CellClass = <CellClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut FadingShade_77: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 256] });
pub static mut UnitShadow_78: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 256] });
pub static mut TranslucentTable_79: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 256] });
pub static mut WhiteTranslucentTable_80: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 256] });
pub static mut BodyShape_85: std::cell::LazyCell<[i16; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16; 32] });
pub static mut DrawShapeCalls_87: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawShapeLastX_88: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawShapeLastY_89: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawShapeLastNum_90: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawShapeLastWindow_91: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawShapeLastFlags_92: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawShapeLastShape_93: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut DrawShapeLastFading_94: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut DrawShapeLastGhost_95: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut DrawShapeLastObj_96: std::cell::LazyCell<*const ObjectClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut ExplosionCalls_97: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ExplosionLastCoord_98: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut ExplosionLastStrength_99: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ExplosionLastWarhead_100: std::cell::LazyCell<WarheadType> =
    std::cell::LazyCell::new(|| unsafe { WarheadType_WARHEAD_NONE });
pub static mut ExplosionLastSource_101: std::cell::LazyCell<*mut TechnoClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut GlyphXPrintCalls_102: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ShortenCalls_119: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DoAtomDamageCalls_104: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut LastAtomHouse_105: std::cell::LazyCell<HousesType> =
    std::cell::LazyCell::new(|| unsafe { HousesType_HOUSE_NONE });
pub static mut LastAtomCell_106: std::cell::LazyCell<i16> =
    std::cell::LazyCell::new(|| unsafe { 0_i16 });
pub static mut ExplosionVictim_120: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut CombatAnimFixture_121: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 });
pub static mut BULLET_POOL_SLOTS_122: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 32 });
pub static mut BulletStorage_123: std::cell::LazyCell<[[u8; 256]; 32]> =
    std::cell::LazyCell::new(|| unsafe { [[0_u8; 256]; 32] });
pub static mut BulletSlotUsed_124: std::cell::LazyCell<[bool; 32]> =
    std::cell::LazyCell::new(|| unsafe { [false; 32] });
pub unsafe fn Bullet_Slot_Index_125(mut ptr: *const BulletClass) -> i32 {
    if (ptr).is_null() {
        return (-1_i32);
    }
    let mut raw_: *const u8 = (ptr as *const u8);
    {
        let mut i: i32 = 0;
        'loop_: while ((i)
            < (*std::cell::LazyCell::force_mut(&mut *&raw mut BULLET_POOL_SLOTS_122)))
        {
            'for_body: {
                if ((raw_)
                    == (((*std::cell::LazyCell::force_mut(&mut *&raw mut BulletStorage_123))
                        [(i) as usize]
                        .as_mut_ptr())
                    .cast_const()))
                {
                    return (i);
                }
            }
            i.postfix_inc();
        }
    }
    return (-1_i32);
}
pub static mut ANIM_POOL_SLOTS_126: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 32 });
pub static mut AnimStorage_127: std::cell::LazyCell<[[u8; 216]; 32]> =
    std::cell::LazyCell::new(|| unsafe { [[0_u8; 216]; 32] });
pub static mut AnimSlotUsed_128: std::cell::LazyCell<[bool; 32]> =
    std::cell::LazyCell::new(|| unsafe { [false; 32] });
pub unsafe fn Anim_Slot_Index_129(mut ptr: *const AnimClass) -> i32 {
    if (ptr).is_null() {
        return (-1_i32);
    }
    let mut raw_: *const u8 = (ptr as *const u8);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut ANIM_POOL_SLOTS_126)))
        {
            'for_body: {
                if ((raw_)
                    == (((*std::cell::LazyCell::force_mut(&mut *&raw mut AnimStorage_127))
                        [(i) as usize]
                        .as_mut_ptr())
                    .cast_const()))
                {
                    return (i);
                }
            }
            i.postfix_inc();
        }
    }
    return (-1_i32);
}
pub static mut BulletTypeSlots_130: std::cell::LazyCell<[BulletTypeClass; 32]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 32, _>(|_| {
            let mut __v: BulletTypeClass = <BulletTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut AnimTypeSlots_131: std::cell::LazyCell<[AnimTypeClass; 130]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 130, _>(|_| {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut OverlayTypeSlots_132: std::cell::LazyCell<[OverlayTypeClass; 64]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut FixtureRegistry_133: std::cell::LazyCell<[*mut ObjectClass; 128]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 128] });
pub static mut FixtureRegistryCount_134: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
impl BulletPoolClass {
    pub unsafe fn ID(this: *const Self, mut ptr: *const BulletClass) -> i32 {
        let mut slot: i32 = (unsafe { Bullet_Slot_Index_125(ptr) });
        return (if ((slot) < (0)) { 0 } else { ((slot) + (1)) });
    }
}
impl BulletPoolClass {
    pub unsafe fn Allocate(this: *mut Self) -> *mut ::libc::c_void {
        (*this).AllocateCalls.postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*std::cell::LazyCell::force_mut(&mut *&raw mut BULLET_POOL_SLOTS_122)))
            {
                'for_body: {
                    if !((*std::cell::LazyCell::force_mut(&mut *&raw mut BulletSlotUsed_124))
                        [(i) as usize])
                    {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut BulletSlotUsed_124))
                            [(i) as usize] = true;
                        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut BulletStorage_123))
                            [(i) as usize]
                            .as_mut_ptr() as *mut ::libc::c_void);
                    }
                }
                i.postfix_inc();
            }
        }
        return std::ptr::null_mut();
    }
}
impl BulletPoolClass {
    pub unsafe fn Free_All(this: *mut Self) -> i32 {
        (*this).FreeAllCalls.postfix_inc();
        let mut freed: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*std::cell::LazyCell::force_mut(&mut *&raw mut BULLET_POOL_SLOTS_122)))
            {
                'for_body: {
                    if (*std::cell::LazyCell::force_mut(&mut *&raw mut BulletSlotUsed_124))
                        [(i) as usize]
                    {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut BulletSlotUsed_124))
                            [(i) as usize] = false;
                        freed.postfix_inc();
                    }
                }
                i.postfix_inc();
            }
        }
        return (freed);
    }
}
impl BulletPoolClass {
    pub unsafe fn Free(this: *mut Self, mut ptr: *mut BulletClass) {
        (*this).FreeCalls.postfix_inc();
        let mut slot: i32 = (unsafe { Bullet_Slot_Index_125((ptr).cast_const()) });
        if ((slot) >= (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BulletSlotUsed_124))[(slot) as usize] =
                false;
        }
    }
}
impl BulletPoolClass {
    pub unsafe fn Count(this: *const Self) -> i32 {
        let mut n: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*std::cell::LazyCell::force_mut(&mut *&raw mut BULLET_POOL_SLOTS_122)))
            {
                'for_body: {
                    if (*std::cell::LazyCell::force_mut(&mut *&raw mut BulletSlotUsed_124))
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
impl BulletPoolClass {
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut BulletClass {
        let mut seen: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*std::cell::LazyCell::force_mut(&mut *&raw mut BULLET_POOL_SLOTS_122)))
            {
                'for_body: {
                    if (*std::cell::LazyCell::force_mut(&mut *&raw mut BulletSlotUsed_124))
                        [(i) as usize]
                    {
                        if ((seen) == (index)) {
                            return ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut BulletStorage_123,
                            ))[(i) as usize]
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
}
impl BulletPoolClass {
    pub unsafe fn Raw_Ptr(this: *const Self, mut index: i32) -> *mut BulletClass {
        if ((index) < (1))
            || ((index) > (*std::cell::LazyCell::force_mut(&mut *&raw mut BULLET_POOL_SLOTS_122)))
        {
            return std::ptr::null_mut();
        }
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut BulletStorage_123))
            [((index) - (1)) as usize]
            .as_mut_ptr() as *mut BulletClass);
    }
}
pub static mut Bullets_107: std::cell::LazyCell<BulletPoolClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BulletPoolClass = <BulletPoolClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
impl BulletTypeHeap {
    pub unsafe fn Ptr(this: *const Self, mut id: i32) -> CCPtr_BulletTypeClass_ {
        if ((id) < (0)) || ((id) >= (32)) {
            return ({
                let mut __v: CCPtr_BulletTypeClass_ = <CCPtr_BulletTypeClass_>::zero_init();
                CCPtr_BulletTypeClass_::construct_2(&raw mut __v, std::ptr::null_mut());
                __v
            });
        }
        return ({
            let mut __v: CCPtr_BulletTypeClass_ = <CCPtr_BulletTypeClass_>::zero_init();
            CCPtr_BulletTypeClass_::construct_2(
                &raw mut __v,
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BulletTypeSlots_130))
                    [(id) as usize] as *mut BulletTypeClass),
            );
            __v
        });
    }
}
pub static mut BulletTypes_108: std::cell::LazyCell<BulletTypeHeap> =
    std::cell::LazyCell::new(|| unsafe { <BulletTypeHeap>::default() });
pub unsafe fn BulletStub_TypeSlot_135(mut id: i32) -> *mut BulletTypeClass {
    if ((id) < (0)) || ((id) >= (32)) {
        return std::ptr::null_mut();
    }
    return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BulletTypeSlots_130))
        [(id) as usize] as *mut BulletTypeClass);
}
impl AnimPoolClass {
    pub unsafe fn ID(this: *const Self, mut ptr: *const AnimClass) -> i32 {
        let mut slot: i32 = (unsafe { Anim_Slot_Index_129(ptr) });
        return (if ((slot) < (0)) { 0 } else { ((slot) + (1)) });
    }
}
impl AnimPoolClass {
    pub unsafe fn Allocate(this: *mut Self) -> *mut ::libc::c_void {
        (*this).AllocateCalls.postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*std::cell::LazyCell::force_mut(&mut *&raw mut ANIM_POOL_SLOTS_126)))
            {
                'for_body: {
                    if !((*std::cell::LazyCell::force_mut(&mut *&raw mut AnimSlotUsed_128))
                        [(i) as usize])
                    {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut AnimSlotUsed_128))
                            [(i) as usize] = true;
                        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut AnimStorage_127))
                            [(i) as usize]
                            .as_mut_ptr() as *mut ::libc::c_void);
                    }
                }
                i.postfix_inc();
            }
        }
        return std::ptr::null_mut();
    }
}
impl AnimPoolClass {
    pub unsafe fn Free_All(this: *mut Self) -> i32 {
        (*this).FreeAllCalls.postfix_inc();
        let mut freed: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*std::cell::LazyCell::force_mut(&mut *&raw mut ANIM_POOL_SLOTS_126)))
            {
                'for_body: {
                    if (*std::cell::LazyCell::force_mut(&mut *&raw mut AnimSlotUsed_128))
                        [(i) as usize]
                    {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut AnimSlotUsed_128))
                            [(i) as usize] = false;
                        freed.postfix_inc();
                    }
                }
                i.postfix_inc();
            }
        }
        return (freed);
    }
}
impl AnimPoolClass {
    pub unsafe fn Free(this: *mut Self, mut ptr: *mut AnimClass) {
        (*this).FreeCalls.postfix_inc();
        let mut slot: i32 = (unsafe { Anim_Slot_Index_129((ptr).cast_const()) });
        if ((slot) >= (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut AnimSlotUsed_128))[(slot) as usize] =
                false;
        }
    }
}
impl AnimPoolClass {
    pub unsafe fn Count(this: *const Self) -> i32 {
        let mut n: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*std::cell::LazyCell::force_mut(&mut *&raw mut ANIM_POOL_SLOTS_126)))
            {
                'for_body: {
                    if (*std::cell::LazyCell::force_mut(&mut *&raw mut AnimSlotUsed_128))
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
impl AnimPoolClass {
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut AnimClass {
        let mut seen: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*std::cell::LazyCell::force_mut(&mut *&raw mut ANIM_POOL_SLOTS_126)))
            {
                'for_body: {
                    if (*std::cell::LazyCell::force_mut(&mut *&raw mut AnimSlotUsed_128))
                        [(i) as usize]
                    {
                        if ((seen) == (index)) {
                            return ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut AnimStorage_127,
                            ))[(i) as usize]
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
pub static mut Anims_103: std::cell::LazyCell<AnimPoolClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimPoolClass = <AnimPoolClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut AnimDummyStorage_136: std::cell::LazyCell<[u8; 216]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 216] });
impl AnimClass {
    pub unsafe fn operator_new(mut _a0: usize) -> *mut ::libc::c_void {
        let mut ptr: *mut ::libc::c_void = (unsafe {
            AnimPoolClass::Allocate(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_103)),
            )
        });
        if !((ptr).is_null()) {
            (unsafe { AbstractClass::Set_Active(&raw mut (*(ptr as *mut AnimClass))) });
        } else {
            (unsafe { GlyphX_Debug_Print_118(c"AnimClass::operator new FAILED".as_ptr()) });
            return ((*std::cell::LazyCell::force_mut(&mut *&raw mut AnimDummyStorage_136))
                .as_mut_ptr() as *mut ::libc::c_void);
        }
        return (ptr);
    }
}
impl AnimClass {}
impl AnimTypeClass {
    pub unsafe fn As_Reference(mut type_: AnimType) -> *mut AnimTypeClass {
        let mut idx: i32 = ((type_ as i32) + (1));
        if ((idx) < (0)) {
            idx = 0;
        }
        if ((idx) >= (130)) {
            idx = 129;
        }
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut AnimTypeSlots_131))
            [(idx) as usize]);
    }
}
pub unsafe fn BulletStub_AnimTypeSlot_137(mut type_: i32) -> *mut AnimTypeClass {
    let mut idx: i32 = ((type_) + (1));
    if ((idx) < (0)) || ((idx) >= (130)) {
        return std::ptr::null_mut();
    }
    return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut AnimTypeSlots_131))[(idx) as usize]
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
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypeSlots_132))
            [(idx) as usize]);
    }
}
pub unsafe fn BulletStub_OverlaySlot_138(mut type_: i32) -> *mut OverlayTypeClass {
    let mut idx: i32 = ((type_) + (1));
    if ((idx) < (0)) || ((idx) >= (64)) {
        return std::ptr::null_mut();
    }
    return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypeSlots_132))
        [(idx) as usize] as *mut OverlayTypeClass);
}
pub unsafe fn Stub_RegisterObject_139(mut obj: *mut ObjectClass) {
    if (obj).is_null() {
        return;
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i)
            < (*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistryCount_134)))
        {
            'for_body: {
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistry_133))
                    [(i) as usize])
                    == (obj))
                {
                    return;
                }
            }
            i.postfix_inc();
        }
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistryCount_134)) < (128)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistry_133))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistryCount_134))
                .postfix_inc()) as usize] = obj;
    }
}
pub unsafe fn Stub_UnregisterObject_140(mut obj: *mut ObjectClass) {
    {
        let mut i: i32 = 0;
        'loop_: while ((i)
            < (*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistryCount_134)))
        {
            'for_body: {
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistry_133))
                    [(i) as usize])
                    == (obj))
                {
                    {
                        let mut j: i32 = ((i) + (1));
                        'loop_: while ((j)
                            < (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut FixtureRegistryCount_134,
                            )))
                        {
                            'for_body: {
                                (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut FixtureRegistry_133,
                                ))[((j) - (1)) as usize] = (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut FixtureRegistry_133,
                                ))[(j) as usize];
                            }
                            j.postfix_inc();
                        }
                    }
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistryCount_134))
                        .postfix_dec();
                    return;
                }
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn Stub_ResetRegistry_141() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistryCount_134)) = 0;
}
pub unsafe fn Registry_Find_142(mut target: i32) -> *mut ObjectClass {
    let mut kind: RTTIType = (unsafe { Target_Kind_7(target) });
    let mut val: i32 = ((unsafe { Target_Value_8(target) }) as i32);
    {
        let mut i: i32 = 0;
        'loop_: while ((i)
            < (*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistryCount_134)))
        {
            'for_body: {
                let mut obj: *mut ObjectClass =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistry_133))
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
            BulletPoolClass::Raw_Ptr(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_107)),
                val,
            )
        });
    }
    if ((kind as i32) == (RTTIType_RTTI_ANIM as i32)) {
        if ((val) >= (1))
            && ((val) <= (*std::cell::LazyCell::force_mut(&mut *&raw mut ANIM_POOL_SLOTS_126)))
        {
            return ((*std::cell::LazyCell::force_mut(&mut *&raw mut AnimStorage_127))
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ShortenCalls_119)).postfix_inc();
    if (obj).is_null() {
        return;
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i)
            < (unsafe {
                AnimPoolClass::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_103)),
                )
            }))
        {
            'for_body: {
                let mut anim: *mut AnimClass = (unsafe {
                    AnimPoolClass::Ptr(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_103)),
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
    mut shapefile: *const ::libc::c_void,
    mut shapenum: i32,
    mut x: i32,
    mut y: i32,
    mut window: WindowNumberType,
    mut flags: i32,
    mut fadingdata: *const ::libc::c_void,
    mut ghostdata: *const ::libc::c_void,
    mut rotation: u8,
    mut virtualscale: i32,
    mut width: i32,
    mut height: i32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeCalls_87)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastObj_96)) = object;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastShape_93)) = shapefile;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastNum_90)) = shapenum;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastX_88)) = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastY_89)) = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastWindow_91)) = (window as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastFlags_92)) = flags;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastFading_94)) = fadingdata;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastGhost_95)) = ghostdata;
}
pub unsafe fn Explosion_Damage_115(
    mut coord: u32,
    mut strength: i32,
    mut source: *mut TechnoClass,
    mut warhead: WarheadType,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ExplosionCalls_97)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ExplosionLastCoord_98)) = coord;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ExplosionLastStrength_99)) = strength;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ExplosionLastSource_101)) = source;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ExplosionLastWarhead_100)) = warhead;
    if !((*std::cell::LazyCell::force_mut(&mut *&raw mut ExplosionVictim_120)).is_null()) {
        (*((*std::cell::LazyCell::force_mut(&mut *&raw mut ExplosionVictim_120))
            as *mut ObjectClass))
            .IsActive = (false as u32);
    }
}
pub unsafe fn Combat_Anim_116(
    mut damage: i32,
    mut warhead: WarheadType,
    mut land: LandType,
) -> AnimType {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut CombatAnimFixture_121)) as AnimType);
}
pub unsafe fn GlyphX_Debug_Print_118(mut message: *const libc::c_char) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GlyphXPrintCalls_102)).postfix_inc();
}
pub unsafe fn BulletStub_SetExplosionVictim_146(mut victim: *mut ::libc::c_void) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ExplosionVictim_120)) = victim;
}
pub unsafe fn BulletStub_SetCombatAnim_147(mut anim: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CombatAnimFixture_121)) = anim;
}
impl BulletClass {
    unsafe fn Code_Pointers(&mut self) {}
}
impl BulletClass {
    unsafe fn Decode_Pointers(&mut self) {}
}
impl DefaultConstructibleUnsafe for CCPtr_BulletTypeClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("CCPtr_BulletTypeClass_::default_constructor is never defined")
    }
}
unsafe impl ObjectClass for BulletClass {
    unsafe fn In_Which_Layer(&self) -> LayerType {
        if ((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) }))
            .IsSubSurface
            != 0)
        {
            return (LayerType_LAYER_SURFACE);
        }
        return (unsafe { ObjectClass::In_Which_Layer((self as *const BulletClass).cast_const()) });
    }
    unsafe fn Sort_Y(&self) -> u32 {
        ();
        ();
        return (unsafe {
            Coord_Move_58(self.Coord, (anon_16_DIR_S as u8), (((256) / (2)) as u16))
        });
    }
    unsafe fn Assign_Target(&mut self, target: i32) {
        self.TarCom = target;
    }
    unsafe fn Unlimbo(&mut self, coord: u32, dir: u8) -> bool {
        ();
        ();
        if !((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) })).IsHigh
            != 0)
        {
            self.Height = 0;
        }
        if (unsafe {
            ObjectClass::Unlimbo((self as *mut BulletClass), coord, (anon_16_DIR_N as u8))
        }) {
            (unsafe {
                let _object: *const ObjectClass = (self as *mut BulletClass);
                let _layer: LayerType = (unsafe { self.In_Which_Layer() });
                DisplayClass::Remove(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_81)),
                    _object,
                    _layer,
                )
            });
            let tcoord: u32 = (unsafe { As_Coord_75(self.TarCom) });
            if (((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) })).ROT
                as i32)
                == (0))
                && (!((*(unsafe {
                    CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class)
                }))
                .IsDropping
                    != 0))
            {
                dir = (unsafe { AbstractClass::Direction_11((self as *mut BulletClass), tcoord) });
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
                    let scatterdist: i32 =
                        (((unsafe { Distance_48(coord, tcoord) }) / (16)) - (64));
                    scatterdist = (unsafe {
                        min_17(
                            scatterdist,
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_71)).HomingScatter,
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
                    let scatterdist: i32 =
                        (((unsafe { Distance_48(coord, tcoord) }) / (16)) - (64));
                    scatterdist = (unsafe {
                        min_17(
                            scatterdist,
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_71))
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
            let range: i32 = 255;
            if !((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) }))
                .IsDropping
                != 0)
            {
                range = (((unsafe { Distance_48(tcoord, self.Coord) }) / (self.MaxSpeed)) + (4));
            }
            let speed: i32 = self.MaxSpeed;
            if ((speed) == (MPHType_MPH_LIGHT_SPEED as i32)) {
                speed = (MPHType_MPH_IMMOBILE as i32);
            }
            if ((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) }))
                .IsArcing
                != 0)
            {
                speed = ((self.MaxSpeed)
                    + ((unsafe {
                        AbstractClass::Distance_15((self as *mut BulletClass), tcoord)
                    }) / (32)));
                speed = (unsafe { max_18(speed, 25) });
            }
            if !((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) }))
                .IsDropping
                != 0)
            {
                (unsafe {
                    FlyClass::Fly_Speed((self as *mut BulletClass), 255, ((speed) as MPHType))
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
                FuseClass::Arm_Fuse(
                    (self as *mut BulletClass),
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
                    AbstractClass::Distance_15((self as *mut BulletClass), tcoord)
                }) / (2))
                    / ((speed) + (1)))
                    * ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_71)).Gravity));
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
                    let anim: *mut AnimClass = {
                        let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                        AnimClass::construct_2(
                            __p,
                            AnimType_ANIM_PARA_BOMB,
                            (unsafe { self.Target_Coord() }),
                            0_u8,
                            (1 as libc::c_char),
                        );
                        __p
                    };
                    if !(anim).is_null() {
                        (unsafe {
                            AnimClass::Attach_To(&raw mut (*anim), (self as *mut BulletClass))
                        });
                    }
                }
            }
            (unsafe {
                let _object: *const ObjectClass = (self as *mut BulletClass);
                let _layer: LayerType = (unsafe { self.In_Which_Layer() });
                DisplayClass::Submit(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_81)),
                    _object,
                    _layer,
                )
            });
            self.PrimaryFacing = {
                let mut __v: FacingClass = <FacingClass>::zero_init();
                FacingClass::construct_1(&raw mut __v, dir);
                __v
            };
            return (true);
        }
        return (false);
    }
    unsafe fn Class_Of(&self) -> *const ObjectTypeClass {
        return &(*(unsafe { CCPtr_BulletTypeClass_::operator_deref(&raw const self.Class) }));
    }
    unsafe fn Detach(&mut self, target: i32, all: bool) {
        ();
        ();
        let obj: *mut ObjectClass = (unsafe { As_Object_110(target, true) });
        if (!((self.Payback).is_null())) && ((obj) == (self.Payback)) {
            if (((unsafe { AbstractClass::What_Am_I(&raw const (*self.Payback)) }) as i32)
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
    unsafe fn Draw_It(&self, x: i32, y: i32, window: WindowNumberType) {
        ();
        ();
        if ((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) }))
            .IsInvisible
            != 0)
        {
            return;
        }
        let shapeptr: *const ::libc::c_void =
            (unsafe { ObjectClass::Get_Image_Data((self as *const BulletClass)) });
        if (shapeptr).is_null() {
            return;
        }
        let shapenum: i32 = (unsafe { BulletClass::Shape_Number((self as *const BulletClass)) });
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
                    let _object: *const ObjectClass = (self as *const BulletClass);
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
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut UnitShadow_78))
                            .as_mut_ptr() as *const ::libc::c_void),
                        (anon_16_DIR_N as u8),
                        256,
                        0,
                        0,
                    )
                });
            } else {
                (unsafe {
                    CC_Draw_Shape_111(
                        (self as *const BulletClass),
                        shapeptr,
                        shapenum,
                        x,
                        y,
                        window,
                        ((((512) | (32)) | (16)) | (256)),
                        std::ptr::null(),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut UnitShadow_78))
                            .as_mut_ptr() as *const ::libc::c_void),
                        (anon_16_DIR_N as u8),
                        256,
                        0,
                        0,
                    )
                });
            }
            y -= (unsafe { Lepton_To_Pixel_29((self.Height as u16)) });
        }
        let flags: i32 = 0;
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
                CC_Draw_Shape_111(
                    (self as *const BulletClass),
                    shapeptr,
                    shapenum,
                    x,
                    y,
                    window,
                    (((((flags) | (512)) | (32)) | (16)) | (256)),
                    std::ptr::null(),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut FadingShade_77)).as_mut_ptr()
                        as *const ::libc::c_void),
                    (anon_16_DIR_N as u8),
                    256,
                    0,
                    0,
                )
            });
        } else {
            (unsafe {
                CC_Draw_Shape_111(
                    (self as *const BulletClass),
                    shapeptr,
                    shapenum,
                    x,
                    y,
                    window,
                    (((flags) | (32)) | (16)),
                    std::ptr::null(),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut UnitShadow_78)).as_mut_ptr()
                        as *const ::libc::c_void),
                    (anon_16_DIR_N as u8),
                    256,
                    0,
                    0,
                )
            });
        }
    }
    unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        ();
        ();
        if (unsafe { ObjectClass::Mark((self as *mut BulletClass), mark) }) {
            if !((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) }))
                .IsInvisible
                != 0)
            {
                (unsafe {
                    let _cell: i16 = (unsafe { Coord_Cell_47(self.Coord) });
                    let _list: *const i16 = (unsafe { self.Occupy_List(false) });
                    DisplayClass::Refresh_Cells(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_81)),
                        _cell,
                        _list,
                    )
                });
            }
            return (true);
        }
        return (false);
    }
    unsafe fn AI(&mut self) {
        ();
        ();
        let coord: u32 = 0_u32;
        (unsafe { ObjectClass::AI((self as *mut BulletClass)) });
        if !(self.IsActive != 0) {
            return;
        }
        let forced: bool = false;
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
        if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_68)) & (1)) != 0)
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
                        let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                        AnimClass::construct_2(
                            __p,
                            AnimType_ANIM_FBALL_FADE,
                            coord,
                            1_u8,
                            (1 as libc::c_char),
                        );
                        __p
                    };
                } else {
                    {
                        let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                        AnimClass::construct_2(
                            __p,
                            AnimType_ANIM_SMOKE_PUFF,
                            coord,
                            1_u8,
                            (1 as libc::c_char),
                        );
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
                    FlyClass::Physics((self as *mut BulletClass), &mut coord, _facing)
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
                        let reveal: bool = false;
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_72)).Type
                            as i32)
                            != (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                        {
                            if (((*self.Payback).House)
                                == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_73)))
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
                                RadarClass::Is_Radar_Active(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_81,
                                    )),
                                )
                            }) {
                                (unsafe {
                                    RadarClass::Radar_Activate(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_81,
                                        )),
                                        1,
                                    )
                                });
                            }
                            {
                                let cell: i16 = 0_i16;
                                'loop_: while ((cell as i32) < ((128) * (128))) {
                                    'for_body: {
                                        (unsafe {
                                            DisplayClass::Map_Cell(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_81,
                                                )),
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
                                RadarClass::Flag_To_Redraw(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_81,
                                    )),
                                    true,
                                )
                            });
                        }
                        (*(*self.Payback).House).IsGPSActive = (true as u32);
                        (*(*self.Payback).House).IsVisionary = (true as u32);
                    }
                    {
                        let __p = (self as *mut BulletClass);
                        if !__p.is_null() {
                            DestructibleUnsafe::destroy(__p);
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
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
                                    AbstractClass::As_Target(&raw const (*self.Payback))
                                });
                                AbstractClass::Distance_14((self as *mut BulletClass), _target)
                            }) > (3072))
                            {
                                {
                                    let __p = (self as *mut BulletClass);
                                    if !__p.is_null() {
                                        DestructibleUnsafe::destroy(__p);
                                        ::std::mem::drop(Box::from_raw(__p))
                                    }
                                };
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
                                FuseClass::Fuse_Checkup((self as *mut BulletClass), _newlocation)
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
                        {
                            let __p = (self as *mut BulletClass);
                            if !__p.is_null() {
                                DestructibleUnsafe::destroy(__p);
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                    break 'switch;
                }
            }
        };
    }
    unsafe fn Occupy_List(&self, _a0: bool) -> *const i16 {
        ();
        ();
        if ((*(unsafe { CCPtr_BulletTypeClass_::operator_arrow(&raw const self.Class) })).IsGigundo
            != 0)
        {
            return ((*std::cell::LazyCell::force_mut(&mut *&raw mut _list_113)).as_mut_ptr())
                .cast_const();
        }
        if ((self.Height) > (0)) {
            let ptr: *const i16 = (unsafe { Coord_Spillage_List_63(self.Coord, 5) });
            let index: i32 = 0;
            let cell1: i16 = (unsafe { Coord_Cell_47(self.Coord) });
            'loop_: while (((*ptr.offset((index) as isize)) as i32) != (32767)) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _list_114))[(index) as usize] =
                    (*ptr.offset((index) as isize));
                index.postfix_inc();
            }
            let coord: u32 = (unsafe {
                let _start: u32 = self.Coord;
                let _distance: u16 = (self.Height as u16);
                Coord_Move_58(_start, (anon_16_DIR_N as u8), _distance)
            });
            let cell2: i16 = (unsafe { Coord_Cell_47(coord) });
            ptr = (unsafe { Coord_Spillage_List_63(coord, 5) });
            'loop_: while (((*ptr) as i32) != (32767)) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _list_114))
                    [(index.postfix_inc()) as usize] =
                    ((((*ptr) as i32) + ((cell2 as i32) - (cell1 as i32))) as i16);
                ptr.postfix_inc();
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _list_114))[(index) as usize] =
                32767_i16;
            return ((*std::cell::LazyCell::force_mut(&mut *&raw mut _list_114)).as_mut_ptr())
                .cast_const();
        }
        return (unsafe { Coord_Spillage_List_63(self.Coord, 10) });
    }
    unsafe fn Overlap_List(&self) -> *const i16 {
        return (unsafe { self.Occupy_List(false) });
    }
    unsafe fn Target_Coord(&self) -> u32 {
        ();
        ();
        return (unsafe {
            let _coord1: u32 = (unsafe { XY_Coord_26(0_u16, (-self.Height as u16)) });
            let _coord2: u32 = self.Coord;
            Coord_Add_32(_coord1, _coord2)
        });
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const PRECISION_20);
    std::cell::LazyCell::force(&*&raw const AdjacentCell_34);
    std::cell::LazyCell::force(&*&raw const AdjacentCoord_35);
    std::cell::LazyCell::force(&*&raw const Facing32Table_36);
    std::cell::LazyCell::force(&*&raw const Pixel2Lepton_62);
    std::cell::LazyCell::force(&*&raw const Frame_68);
    std::cell::LazyCell::force(&*&raw const GameActive_69);
    std::cell::LazyCell::force(&*&raw const ScenarioInit_70);
    std::cell::LazyCell::force(&*&raw const RandomPickCalls_49);
    std::cell::LazyCell::force(&*&raw const Rule_71);
    std::cell::LazyCell::force(&*&raw const Session_72);
    std::cell::LazyCell::force(&*&raw const PlayerPtr_73);
    std::cell::LazyCell::force(&*&raw const Map_81);
    std::cell::LazyCell::force(&*&raw const Logic_82);
    std::cell::LazyCell::force(&*&raw const StubMapCells_76);
    std::cell::LazyCell::force(&*&raw const FadingShade_77);
    std::cell::LazyCell::force(&*&raw const UnitShadow_78);
    std::cell::LazyCell::force(&*&raw const TranslucentTable_79);
    std::cell::LazyCell::force(&*&raw const WhiteTranslucentTable_80);
    std::cell::LazyCell::force(&*&raw const BodyShape_85);
    std::cell::LazyCell::force(&*&raw const DrawShapeCalls_87);
    std::cell::LazyCell::force(&*&raw const DrawShapeLastX_88);
    std::cell::LazyCell::force(&*&raw const DrawShapeLastY_89);
    std::cell::LazyCell::force(&*&raw const DrawShapeLastNum_90);
    std::cell::LazyCell::force(&*&raw const DrawShapeLastWindow_91);
    std::cell::LazyCell::force(&*&raw const DrawShapeLastFlags_92);
    std::cell::LazyCell::force(&*&raw const DrawShapeLastShape_93);
    std::cell::LazyCell::force(&*&raw const DrawShapeLastFading_94);
    std::cell::LazyCell::force(&*&raw const DrawShapeLastGhost_95);
    std::cell::LazyCell::force(&*&raw const DrawShapeLastObj_96);
    std::cell::LazyCell::force(&*&raw const ExplosionCalls_97);
    std::cell::LazyCell::force(&*&raw const ExplosionLastCoord_98);
    std::cell::LazyCell::force(&*&raw const ExplosionLastStrength_99);
    std::cell::LazyCell::force(&*&raw const ExplosionLastWarhead_100);
    std::cell::LazyCell::force(&*&raw const ExplosionLastSource_101);
    std::cell::LazyCell::force(&*&raw const GlyphXPrintCalls_102);
    std::cell::LazyCell::force(&*&raw const ShortenCalls_119);
    std::cell::LazyCell::force(&*&raw const DoAtomDamageCalls_104);
    std::cell::LazyCell::force(&*&raw const LastAtomHouse_105);
    std::cell::LazyCell::force(&*&raw const LastAtomCell_106);
    std::cell::LazyCell::force(&*&raw const ExplosionVictim_120);
    std::cell::LazyCell::force(&*&raw const CombatAnimFixture_121);
    std::cell::LazyCell::force(&*&raw const BULLET_POOL_SLOTS_122);
    std::cell::LazyCell::force(&*&raw const BulletStorage_123);
    std::cell::LazyCell::force(&*&raw const BulletSlotUsed_124);
    std::cell::LazyCell::force(&*&raw const ANIM_POOL_SLOTS_126);
    std::cell::LazyCell::force(&*&raw const AnimStorage_127);
    std::cell::LazyCell::force(&*&raw const AnimSlotUsed_128);
    std::cell::LazyCell::force(&*&raw const BulletTypeSlots_130);
    std::cell::LazyCell::force(&*&raw const AnimTypeSlots_131);
    std::cell::LazyCell::force(&*&raw const OverlayTypeSlots_132);
    std::cell::LazyCell::force(&*&raw const FixtureRegistry_133);
    std::cell::LazyCell::force(&*&raw const FixtureRegistryCount_134);
    std::cell::LazyCell::force(&*&raw const Bullets_107);
    std::cell::LazyCell::force(&*&raw const BulletTypes_108);
    std::cell::LazyCell::force(&*&raw const Anims_103);
    std::cell::LazyCell::force(&*&raw const AnimDummyStorage_136);
}
