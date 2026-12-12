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
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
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
pub type VocType = i32;
pub const VocType_VOC_NONE: VocType = 0;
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
                .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_20)))));
    }
    pub unsafe fn operator_ge_9(this: *const Self, rvalue: *const fixed) -> bool {
        return (((*this).Raw) >= ((*rvalue).Raw));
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
}
impl CopyAssignableUnsafe for CCPtr_AnimTypeClass_ {
    unsafe fn copy_assign(
        this: *mut Self,
        rvalue: *const CCPtr_AnimTypeClass_,
    ) -> *mut CCPtr_AnimTypeClass_ {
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
pub static mut AdjacentCell_36: std::cell::LazyCell<[i16; 8]> =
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
pub static mut AdjacentCoord_37: std::cell::LazyCell<[u32; 8]> =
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
pub static mut Facing32Table_38: std::cell::LazyCell<[u8; 256]> =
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
pub unsafe fn Dir_To_32_39(mut facing: u8) -> i32 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Facing32Table_38))[(facing) as usize]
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
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut AdjacentCoord_37))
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
        + ((*std::cell::LazyCell::force_mut(&mut *&raw mut AdjacentCell_36))[(dir) as usize]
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RandomPickCalls_51)).postfix_inc();
    return (low);
}
pub unsafe fn Random_Pick_53(mut low: SmudgeType, mut high: SmudgeType) -> SmudgeType {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RandomPickCalls_51)).postfix_inc();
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
pub unsafe fn Move_Point_56(x: *mut i16, y: *mut i16, mut dir: u8, mut distance: u16) {
    distance = distance;
    {
        let __tmp_1 = (unsafe {
            calcx_54(
                ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _cos_table_59))
                    .offset((dir) as isize)) as i16),
                (distance as i16),
            )
        });
        (*x) = (((*x) as i32) + __tmp_1) as i16
    };
    {
        let __tmp_2 = (unsafe {
            calcy_55(
                ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _sin_table_60))
                    .offset((dir) as isize)) as i16),
                (distance as i16),
            )
        });
        (*y) = (((*y) as i32) + __tmp_2) as i16
    };
}
static mut CosTable_57: std::cell::LazyCell<[u8; 256]> = std::cell::LazyCell::new(|| unsafe {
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
static mut SinTable_58: std::cell::LazyCell<[u8; 256]> = std::cell::LazyCell::new(|| unsafe {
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
static mut _cos_table_59: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe {
        ((&(*std::cell::LazyCell::force_mut(&mut *&raw mut CosTable_57))[(0) as usize] as *const u8)
            as *const u8 as *mut libc::c_char)
            .cast_const()
    });
static mut _sin_table_60: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe {
        ((&(*std::cell::LazyCell::force_mut(&mut *&raw mut SinTable_58))[(0) as usize] as *const u8)
            as *const u8 as *mut libc::c_char)
            .cast_const()
    });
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
pub static mut Pixel2Lepton_65: std::cell::LazyCell<[u8; 24]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            0_u8, 11_u8, 21_u8, 32_u8, 43_u8, 53_u8, 64_u8, 75_u8, 85_u8, 96_u8, 107_u8, 117_u8,
            128_u8, 139_u8, 149_u8, 160_u8, 171_u8, 181_u8, 192_u8, 203_u8, 213_u8, 224_u8, 235_u8,
            245_u8,
        ]
    });
pub unsafe fn Coord_Spillage_List_66(mut coord: u32, mut maxsize: i32) -> *const i16 {
    let mut index: i32 = 0;
    let mut x: i32 = 0_i32;
    let mut y: i32 = 0_i32;
    if ((maxsize) > ((24) * (2))) {
        return (&(*std::cell::LazyCell::force_mut(&mut *&raw mut _gigundo_70))[(0) as usize]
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_68))
            [(index.postfix_inc()) as usize] = 0_i16;
        if ((left) < (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_68))
                [(index.postfix_inc()) as usize] = (-1_i32 as i16);
        }
        if ((right) >= (24)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_68))
                [(index.postfix_inc()) as usize] = 1_i16;
        }
        if ((top) < (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_68))
                [(index.postfix_inc()) as usize] = (-128_i32 as i16);
        }
        if ((bottom) >= (24)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_68))
                [(index.postfix_inc()) as usize] = 128_i16;
        }
        if ((left) < (0)) && ((top) < (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_68))
                [(index.postfix_inc()) as usize] = (-((128) + (1)) as i16);
        }
        if ((right) >= (24)) && ((bottom) >= (24)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_68))
                [(index.postfix_inc()) as usize] = (((128) + (1)) as i16);
        }
        if ((left) < (0)) && ((bottom) >= (24)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_68))
                [(index.postfix_inc()) as usize] = (((128) - (1)) as i16);
        }
        if ((right) >= (24)) && ((top) < (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_68))
                [(index.postfix_inc()) as usize] = (-((128) - (1)) as i16);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_68))[(index) as usize] = 32767_i16;
        return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_68))[(0) as usize]
            as *mut i16)
            .cast_const();
    }
    let mut posval: i32 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Pixel2Lepton_65))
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
    return (&(*std::cell::LazyCell::force_mut(&mut *&raw mut _MoveSpillage_67))
        [((*std::cell::LazyCell::force_mut(&mut *&raw mut _SpillTable_69))[(index) as usize])
            as usize][(0) as usize] as *const i16);
}
static mut _MoveSpillage_67: std::cell::LazyCell<[[i16; 5]; 9]> =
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
static mut _manual_68: std::cell::LazyCell<[i16; 10]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16; 10] });
static mut _SpillTable_69: std::cell::LazyCell<[i8; 16]> = std::cell::LazyCell::new(|| unsafe {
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
static mut _gigundo_70: std::cell::LazyCell<[i16; 26]> = std::cell::LazyCell::new(|| unsafe {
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
pub unsafe fn Distance_77(mut target1: i32, mut target2: i32) -> i32 {
    return (unsafe {
        let _coord1: u32 = (unsafe { As_Coord_78(target1) });
        let _coord2: u32 = (unsafe { As_Coord_78(target2) });
        Distance_50(_coord1, _coord2)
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
    pub VirtualName: *const libc::c_char,
    pub VirtualAnim: AnimType,
    pub IniName: *const libc::c_char,
}
impl AnimTypeClass {
    pub unsafe fn Get_Image_Data(this: *const Self) -> *const ::libc::c_void {
        return ((*this).ImageData);
    }
}
impl DefaultConstructibleUnsafe for AnimTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsNormalized).write(0_u32);
        (&raw mut (*this).IsGroundLayer).write(0_u32);
        (&raw mut (*this).IsTranslucent).write(0_u32);
        (&raw mut (*this).IsWhiteTrans).write(0_u32);
        (&raw mut (*this).IsFlameThrower).write(0_u32);
        (&raw mut (*this).IsScorcher).write(0_u32);
        (&raw mut (*this).IsCraterForming).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).IsTheater).write(0_u32);
        (&raw mut (*this).Type).write(AnimType_ANIM_NONE);
        (&raw mut (*this).Size).write(0);
        (&raw mut (*this).Biggest).write(0);
        fixed::construct_1(&raw mut (*this).Damage, 0);
        (&raw mut (*this).Delay).write(0);
        (&raw mut (*this).Start).write(0);
        (&raw mut (*this).LoopStart).write(0);
        (&raw mut (*this).LoopEnd).write(0);
        (&raw mut (*this).Stages).write(0);
        (&raw mut (*this).Loops).write(1);
        (&raw mut (*this).Sound).write(VocType_VOC_NONE);
        (&raw mut (*this).ChainTo).write(AnimType_ANIM_NONE);
        (&raw mut (*this).VirtualStages).write(-1_i32);
        (&raw mut (*this).VirtualScale).write(256);
        (&raw mut (*this).VirtualName).write(std::ptr::null());
        (&raw mut (*this).VirtualAnim).write(AnimType_ANIM_NONE);
        (&raw mut (*this).IniName).write(std::ptr::null());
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
    pub RemapTableValue: *const ::libc::c_void,
}
impl HouseClass {
    pub unsafe fn Remap_Table(this: *const Self, mut forced: bool) -> *const ::libc::c_void {
        return ((*this).RemapTableValue);
    }
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).IsHuman).write(0_u32);
        (&raw mut (*this).IsGPSActive).write(0_u32);
        (&raw mut (*this).IsVisionary).write(0_u32);
        (&raw mut (*this).RemapTableValue).write(std::ptr::null());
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
            return (((unsafe { Dir_To_32_39((*this).CurrentFacing) })
                != (unsafe { Dir_To_32_39(oldfacing) })) as i32);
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
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubMapCells_79))
            [((((unsafe { Coord_Cell_49(coord) }) as u16) as i32) & (16383)) as usize]);
    }
    pub unsafe fn operator_index_3(this: *const Self, mut coord: u32) -> *const CellClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut StubMapCells_79))
            [((((unsafe { Coord_Cell_49(coord) }) as u16) as i32) & (16383)) as usize]);
    }
    pub unsafe fn operator_index_4(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubMapCells_79))
            [(((cell as u16) as i32) & (16383)) as usize]);
    }
    pub unsafe fn operator_index_5(this: *const Self, mut cell: i16) -> *const CellClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut StubMapCells_79))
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
impl DefaultConstructibleUnsafe for MapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).NearbyResult).write(0_i16);
        (&raw mut (*this).NearbyCalls).write(0);
        (&raw mut (*this).LastNearbyCell).write(0_i16);
        (&raw mut (*this).SightCalls).write(0);
        (&raw mut (*this).LastSightCell).write(0_i16);
        (&raw mut (*this).LastSightRange).write(0);
        (&raw mut (*this).LastSightHouse).write(std::ptr::null_mut());
        (&raw mut (*this).LastSightIncremental).write(false);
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
            Direction_44(
                (unsafe { AbstractClass::Center_Coord(this) }),
                (unsafe { AbstractClass::Target_Coord(&raw const (*object)) }),
            )
        });
    }
    pub unsafe fn Direction_11(this: *const Self, mut coord: u32) -> u8 {
        return (unsafe { Direction_44((unsafe { AbstractClass::Center_Coord(this) }), coord) });
    }
    pub unsafe fn Direction_12(this: *const Self, mut target: i32) -> u8 {
        return (unsafe {
            Direction_44(
                (unsafe { AbstractClass::Center_Coord(this) }),
                (unsafe { As_Coord_78(target) }),
            )
        });
    }
    pub unsafe fn Direction_13(this: *const Self, mut cell: i16) -> u8 {
        return (unsafe {
            Direction_45(
                (unsafe { Coord_Cell_49((unsafe { AbstractClass::Center_Coord(this) })) }),
                cell,
            )
        });
    }
    pub unsafe fn Distance_15(this: *const Self, mut coord: u32) -> i32 {
        return (unsafe { Distance_50((unsafe { AbstractClass::Center_Coord(this) }), coord) });
    }
    pub unsafe fn Distance_16(this: *const Self, mut object: *const AbstractClass) -> i32 {
        return (unsafe {
            Distance_50(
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
pub type anon_86 = u32;
pub const anon_86_FLIGHT_LEVEL: anon_86 = 256;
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
            < ((anon_86_FLIGHT_LEVEL as i32) - ((anon_86_FLIGHT_LEVEL as i32) / (3))))
        {
            return (LayerType_LAYER_GROUND);
        }
        return (LayerType_LAYER_TOP);
    }
    pub unsafe fn Target_Coord(this: *const Self) -> u32 {
        return (unsafe {
            let _coord1: u32 = (unsafe { XY_Coord_26(0_u16, ((-(*this).Height as i16) as u16)) });
            let _coord2: u32 = (unsafe { ObjectClass::Center_Coord(this) });
            Coord_Add_34(_coord1, _coord2)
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
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_72))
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
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_84)),
                    _object,
                    _layer,
                )
            });
            if ((*(unsafe { ObjectClass::Class_Of((this).cast_const()) })).IsSentient != 0) {
                (unsafe {
                    LogicStub::Delete(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_85)),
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
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_72))
            && ((*this).IsInLimbo != 0))
            && (!((*this).IsDown != 0))
        {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_73)) != 0)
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
                                        &mut *&raw mut Map_84,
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
                                        &mut *&raw mut Logic_85,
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
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_84)),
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
                (unsafe { Shorten_Attached_Anims_87(this) });
            }
            if ((*this).IsAnimAttached != 0) {
                (*this).Riser -= 1;
                (*this).Riser = (unsafe { max_18((*this).Riser, -3_i32) });
            } else {
                (*this).Riser -= (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_74)).Gravity;
                (*this).Riser = (unsafe { max_18((*this).Riser, -100_i32) });
            }
            if ((layer as i32)
                != ((unsafe { ObjectClass::In_Which_Layer((this).cast_const()) }) as i32))
            {
                (unsafe {
                    DisplayClass::Remove(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_84)),
                        (this).cast_const(),
                        layer,
                    )
                });
                (unsafe {
                    let _object: *const ObjectClass = (this).cast_const();
                    let _layer: LayerType =
                        (unsafe { ObjectClass::In_Which_Layer((this).cast_const()) });
                    DisplayClass::Submit(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_84)),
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
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_84)),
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
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_84)),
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
                            let _cell: i16 = (unsafe { Coord_Cell_49((*this).Coord) });
                            let _object: *mut ObjectClass = this;
                            MapClass::Overlap_Up(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_84)),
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
                            let _cell: i16 = (unsafe { Coord_Cell_49((*this).Coord) });
                            let _object: *mut ObjectClass = this;
                            MapClass::Overlap_Down(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_84)),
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
                cell = (unsafe { Coord_Cell_49((*this).Coord) });
            } else {
                tech = std::ptr::null_mut();
            }
            if ((mark as i32) == (MarkType_MARK_DOWN as i32)) && (!((*this).IsDown != 0)) {
                if ((!(tech).is_null())
                    && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Type as i32)
                        == (GameEnum_GAME_NORMAL as i32)))
                    && (((unsafe { ObjectClass::In_Which_Layer((this).cast_const()) }) as i32)
                        == (LayerType_LAYER_GROUND as i32))
                {
                    (unsafe {
                        CellClass::Adjust_Threat(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_4(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_84,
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
                    && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Type as i32)
                        == (GameEnum_GAME_NORMAL as i32)))
                    && (((unsafe { ObjectClass::In_Which_Layer((this).cast_const()) }) as i32)
                        == (LayerType_LAYER_GROUND as i32))
                {
                    (unsafe {
                        CellClass::Adjust_Threat(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_4(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_84,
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
                        let _cell: i16 = (unsafe { Coord_Cell_49((*this).Coord) });
                        let _object: *mut ObjectClass = this;
                        MapClass::Overlap_Up(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_84)),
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
pub type BuildingType = u32;
pub const BuildingType_STRUCT_MSLO: BuildingType = 42;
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
        let mut obj: *mut BuildingClass = (unsafe { As_Building_89(target, true) });
        let mut dist: i32 =
            (unsafe { AbstractClass::Distance_15(this, (unsafe { As_Coord_78(target) })) });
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
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct FrameTimerClass {}
impl FrameTimerClass {
    pub unsafe fn operator_call(this: *const Self) -> u32 {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_71)) as u32);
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
    Default,
)]
#[cpp_from(u32, construct_1, value)]
#[cpp_from(NoInitClass, construct_2, ptr)]
#[cpp_into(u32, to_u32)]
pub struct CDTimerClass_FrameTimerClass_ {
    TimerObj: FrameTimerClass,
    DelayTime: u32,
    Started: u32,
    WasStarted: bool,
}
impl CDTimerClass_FrameTimerClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut set: u32) {
        (&raw mut (*this).TimerObj).write(<FrameTimerClass>::default());
        (&raw mut (*this).DelayTime).write(set);
        (&raw mut (*this).Started).write(
            (unsafe { FrameTimerClass::operator_call(&raw const (*this).TimerObj) })
                .wrapping_sub(0_u32),
        );
        (&raw mut (*this).WasStarted).write(false);
    }
    pub unsafe fn construct_2(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).TimerObj).write(<FrameTimerClass>::default());
        (&raw mut (*this).DelayTime).write(0_u32);
        (&raw mut (*this).Started).write(0_u32);
        (&raw mut (*this).WasStarted).write(false);
    }
    pub unsafe fn Value(this: *const Self) -> u32 {
        let mut remain: u32 = (*this).DelayTime;
        if (((*this).Started as u64) != (4294967295_u64)) {
            let mut value: u32 =
                (unsafe { FrameTimerClass::operator_call(&raw const (*this).TimerObj) })
                    .wrapping_sub((*this).Started);
            if ((value) < (remain)) {
                return ((remain).wrapping_sub(value));
            }
            return ((0) as u32);
        }
        return (remain);
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (unsafe { CDTimerClass_FrameTimerClass_::Value(this) });
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct StageClass {
    Stage: u32,
    Timer: CDTimerClass_FrameTimerClass_,
    Rate: i32,
}
impl StageClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Stage).write(0_u32);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).Timer, x);
        (&raw mut (*this).Rate).write(0);
    }
    pub unsafe fn Fetch_Stage(this: *const Self) -> i32 {
        return (((*this).Stage) as i32);
    }
    pub unsafe fn Fetch_Timer(this: *const Self) -> u32 {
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
                <CDTimerClass_FrameTimerClass_>::zero_init();
            CDTimerClass_FrameTimerClass_::construct_1(&raw mut __v, (rate as u32));
            __v
        };
        (*this).Rate = rate;
    }
    pub unsafe fn AI(this: *mut Self) {}
    pub unsafe fn About_To_Change(this: *const Self) -> bool {
        return (((unsafe { CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).Timer) })
            == (0_u32))
            && (((*this).Rate) != (0)));
    }
    pub unsafe fn Graphic_Logic(this: *mut Self) -> bool {
        if (unsafe { StageClass::About_To_Change((this).cast_const()) }) {
            (*this).Stage.postfix_inc();
            (*this).Timer = {
                let mut __v: CDTimerClass_FrameTimerClass_ =
                    <CDTimerClass_FrameTimerClass_>::zero_init();
                CDTimerClass_FrameTimerClass_::construct_1(&raw mut __v, ((*this).Rate as u32));
                __v
            };
            return (true);
        }
        return (false);
    }
}
impl DefaultConstructibleUnsafe for StageClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Stage).write(0_u32);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).Timer, 0_u32);
        (&raw mut (*this).Rate).write(0);
    }
}
impl Default for StageClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: StageClass = <StageClass>::zero_init();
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
    Default,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct SmudgeClass {
    pub Type: SmudgeType,
    pub Coord: u32,
}
impl SmudgeClass {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Type).write(SmudgeType_SMUDGE_NONE);
        (&raw mut (*this).Coord).write(0_u32);
    }
}
pub type BenchType = i32;
pub const BenchType_BENCH_ANIMS: BenchType = 0;
pub unsafe fn BStart_114(mut bench: BenchType) {}
pub unsafe fn BEnd_115(mut bench: BenchType) {}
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
pub struct FILETIME {
    pub dwLowDateTime: u32,
    pub dwHighDateTime: u32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
                delay = (*std::cell::LazyCell::force_mut(&mut *&raw mut _adjust_116))
                    [((delay) - (1)) as usize]
                    [(*std::cell::LazyCell::force_mut(&mut *&raw mut GameSpeed_113)) as usize];
            } else {
                delay = (((delay) * (8))
                    / ((*std::cell::LazyCell::force_mut(&mut *&raw mut GameSpeed_113)) + (1)));
            }
        }
        return (delay);
    }
}
impl DefaultConstructibleUnsafe for OptionsClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Normalize_Delay_Calls).write(0);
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
static mut _adjust_116: std::cell::LazyCell<[[i32; 8]; 4]> = std::cell::LazyCell::new(|| unsafe {
    [
        [2, 2, 1, 1, 1, 1, 1, 1],
        [3, 3, 3, 2, 2, 2, 1, 1],
        [5, 4, 4, 3, 3, 2, 2, 1],
        [7, 6, 5, 4, 4, 4, 3, 2],
    ]
});
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ColorRemapClass {
    pub RemapTable: *const ::libc::c_void,
}
impl DefaultConstructibleUnsafe for ColorRemapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).RemapTable).write(std::ptr::null());
    }
}
impl Default for ColorRemapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ColorRemapClass = <ColorRemapClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub type PlayerColorType = u32;
pub const PlayerColorType_PCOLOR_GOLD: PlayerColorType = 0;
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
pub struct AnimTypeHeap {}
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
#[cpp_into(AnimType, to_AnimType)]
pub struct AnimClass {
    Class: CCPtr_AnimTypeClass_,
    pub xObject: i32,
    pub SortTarget: i32,
    pub OwnerHouse: HousesType,
    pub Loops: libc::c_char,
    IsToDelete: u32,
    IsBrandNew: u32,
    IsInvisible: u32,
    VisibleFlags: u32,
    Delay: i32,
    Accum: fixed,
    AttachLayer: LayerType,
    VirtualAnimTarget: i32,
    KillTime: u64,
    SaveLoadPadding: [u8; 24],
}
impl AnimClass {
    pub unsafe fn construct_2(
        this: *mut Self,
        mut animnum: AnimType,
        mut coord: u32,
        mut timedelay: u8,
        mut loop_: libc::c_char,
    ) {
        (&raw mut (*this).Class).write(
            (unsafe {
                AnimTypeHeap::Ptr(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut AnimTypes_119)),
                    (animnum as i32),
                )
            }),
        );
        (&raw mut (*this).xObject).write((0 as i32));
        (&raw mut (*this).SortTarget).write((0 as i32));
        (&raw mut (*this).OwnerHouse).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).Loops).write((1 as libc::c_char));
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
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_112)) =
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
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_112)) = false;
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
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_117)),
                        (*(unsafe {
                            CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class)
                        }))
                        .Delay,
                    )
                });
                StageClass::Set_Rate(this, _rate)
            });
        } else {
            (unsafe {
                let _rate: i32 =
                    (*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) }))
                        .Delay;
                StageClass::Set_Rate(this, _rate)
            });
        }
        (unsafe { StageClass::Set_Stage(this, 0) });
        if ((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .IsGroundLayer
            != 0)
        {
            (*this).Height = (anon_86_FLIGHT_LEVEL as i32);
        }
        (unsafe { ObjectClass::Unlimbo(this, coord, (anon_16_DIR_N as u8)) });
        (*this).VisibleFlags = (-1_i32 as u32);
        if (((unsafe { AnimClass::to_AnimType(&raw const (*this)) }) as i32)
            == (AnimType_ANIM_LZ_SMOKE as i32))
        {
            (unsafe {
                MapClass::Sight_From(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_84)),
                    (unsafe { Coord_Cell_49(coord) }),
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_74)).DropZoneRadius)
                        / (256)),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_76)),
                    false,
                )
            });
        }
        if (((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) })).Loops)
            >= (0))
        {
            (*this).Loops = (((unsafe { max_18((loop_ as i32), 1) })
                * ((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) }))
                    .Loops)) as libc::c_char);
            (*this).Loops = ((unsafe { max_18(((*this).Loops as i32), 1) }) as libc::c_char);
        } else {
            (*this).Loops =
                ((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) }))
                    .Loops as libc::c_char);
        }
        if !((*this).Delay != 0) {
            (unsafe { AnimClass::Start(this) });
        }
        if (((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .VirtualAnim as i32)
            != (AnimType_ANIM_NONE as i32))
        {
            let mut virtual_anim: *mut AnimClass = {
                let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                AnimClass::construct_3(
                    __p,
                    (*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) }))
                        .VirtualAnim,
                    (*this).Coord,
                    timedelay,
                    loop_,
                );
                __p
            };
            if !((virtual_anim).is_null()) {
                (unsafe { AnimClass::Make_Invisible(&raw mut (*virtual_anim)) });
                (*this).VirtualAnimTarget =
                    (unsafe { AbstractClass::As_Target(&raw const (*virtual_anim)) });
            } else {
                (*this).VirtualAnimTarget = (0 as i32);
            }
        } else {
            (*this).VirtualAnimTarget = (0 as i32);
        }
    }
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        CCPtr_AnimTypeClass_::construct_1(&raw mut (*this).Class, x);
        (&raw mut (*this).xObject).write(0_i32);
        (&raw mut (*this).SortTarget).write(0_i32);
        (&raw mut (*this).OwnerHouse).write((0 as libc::c_char));
        (&raw mut (*this).Loops).write((0 as libc::c_char));
        (&raw mut (*this).IsToDelete).write(0_u32);
        (&raw mut (*this).IsBrandNew).write(0_u32);
        (&raw mut (*this).IsInvisible).write(0_u32);
        (&raw mut (*this).VisibleFlags).write(0_u32);
        (&raw mut (*this).Delay).write(0_i32);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Accum);
        (&raw mut (*this).AttachLayer).write((0 as libc::c_char));
        (&raw mut (*this).VirtualAnimTarget).write(0_i32);
        (&raw mut (*this).KillTime).write(0_u64);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 24]);
    }
    pub unsafe fn to_AnimType(this: *const Self) -> AnimType {
        return (*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) })).Type;
    }
    pub unsafe fn operator_new_6(
        mut _a0: usize,
        mut ptr: *mut ::libc::c_void,
    ) -> *mut ::libc::c_void {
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
}
static mut _simple_124: std::cell::LazyCell<[i16; 1]> =
    std::cell::LazyCell::new(|| unsafe { [32767_i16] });
static mut OverlapAtom_125: std::cell::LazyCell<[i16; 16]> = std::cell::LazyCell::new(|| unsafe {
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
});
static mut OverlapFlag_126: std::cell::LazyCell<[i16; 7]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_i16,
        1_i16,
        (-128_i32 as i16),
        (-((128) - (1)) as i16),
        128_i16,
        (((128) + (1)) as i16),
        32767_i16,
    ]
});
static mut _list_127: std::cell::LazyCell<[i16; 1]> =
    std::cell::LazyCell::new(|| unsafe { [32767_i16] });
pub unsafe fn Anim_From_Name_131(mut name: *const libc::c_char) -> AnimType {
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
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_106)),
                    )
                }))
            {
                'for_body: {
                    let anim: *mut AnimClass = &mut (*(unsafe {
                        AnimPoolClass::Ptr(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_106)),
                            index,
                        )
                    }));
                    if ((unsafe { As_Object_123((*anim).xObject, true) }) == (obj)) {
                        (*anim).Loops = (0 as libc::c_char);
                    }
                }
                index.postfix_inc();
            }
        }
    }
}
impl AnimClass {
    unsafe fn Sort_Y(&self) -> u32 {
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
}
impl AnimClass {
    unsafe fn Center_Coord(&self) -> u32 {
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
}
impl AnimClass {
    unsafe fn Render(&self, forced: bool) -> bool {
        ();
        ();
        if (self.Delay != 0) {
            return (false);
        }
        if (*(unsafe {
            MapClass::operator_index_2(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_84)),
                (unsafe { self.Center_Coord() }),
            )
        }))
        .IsVisible
        {
            self.IsToDisplay = (true as u32);
        }
        return (unsafe { ObjectClass::Render((self as *const AnimClass).cast_const(), forced) });
    }
}
impl AnimClass {
    unsafe fn Draw_It(&self, x: i32, y: i32, window: WindowNumberType) {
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
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_112)) =
                ((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class) }))
                    .IsTheater
                    != 0);
            let shapefile: *const ::libc::c_void =
                (unsafe { ObjectClass::Get_Image_Data((self as *const AnimClass)) });
            if !((shapefile).is_null()) {
                let transtable: *const ::libc::c_void = std::ptr::null();
                let shapenum: i32 =
                    (((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class) }))
                        .Start)
                        + (unsafe { StageClass::Fetch_Stage((self as *const AnimClass)) }));
                let remap: *const ::libc::c_void = std::ptr::null();
                let flags: i32 = ((32) | (16));
                let alt: bool = false;
                let width: i32 = 0;
                let height: i32 = 0;
                'switch: {
                    match {
                        ((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class) }))
                            .Type as i32)
                    } {
                        __v if __v == (AnimType_ANIM_ATOM_BLAST as i32) => {
                            transtable =
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut UnitShadow_81))
                                    .as_mut_ptr()
                                    as *const ::libc::c_void);
                            break 'switch;
                        }
                        __v if __v == (AnimType_ANIM_FLAG as i32) => {
                            x += (((24) / (2)) - (2));
                            y += ((((3) * (24)) / (4))
                                - (unsafe { Get_Build_Frame_Height_128(shapefile) }));
                            transtable =
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut UnitShadow_81))
                                    .as_mut_ptr()
                                    as *const ::libc::c_void);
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
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut WhiteTranslucentTable_83))
                            .as_mut_ptr() as *const ::libc::c_void);
                }
                if ((transtable).is_null())
                    && ((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class) }))
                        .IsTranslucent
                        != 0)
                {
                    transtable =
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut TranslucentTable_82))
                            .as_mut_ptr() as *const ::libc::c_void);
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
                        remap = (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_118))
                            [(PlayerColorType_PCOLOR_GOLD) as usize]
                            .RemapTable;
                    }
                }
                if !((transtable).is_null()) {
                    flags = ((flags) | (4096));
                }
                if ((window as i32) == (WindowNumberType_WINDOW_VIRTUAL as i32))
                    || ((unsafe { StageClass::Fetch_Stage((self as *const AnimClass)) })
                        < ((*(unsafe {
                            CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .Stages))
                {
                    (unsafe {
                        let _object: *const ObjectClass = (self as *const AnimClass);
                        let _virtualscale: i32 = (*(unsafe {
                            CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .VirtualScale;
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
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_112)) = false;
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
}
impl AnimClass {
    unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        ();
        ();
        if (unsafe { ObjectClass::Mark((self as *mut AnimClass), mark) }) {
            (unsafe {
                let _cell: i16 = (unsafe { Coord_Cell_49((unsafe { self.Center_Coord() })) });
                let _list: *const i16 = (unsafe { self.Overlap_List() });
                DisplayClass::Refresh_Cells(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_84)),
                    _cell,
                    _list,
                )
            });
            return (true);
        }
        return (false);
    }
}
impl AnimClass {
    unsafe fn Overlap_List(&self) -> *const i16 {
        ();
        ();
        if (self.IsToDelete != 0) {
            return (*std::cell::LazyCell::force_mut(&mut *&raw mut _list_127)).as_ptr();
        }
        if (((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class) })).Type
            as i32)
            == (AnimType_ANIM_ATOM_BLAST as i32))
        {
            return (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlapAtom_125)).as_ptr();
        }
        if (((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class) })).Type
            as i32)
            == (AnimType_ANIM_FLAG as i32))
        {
            return (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlapFlag_126)).as_ptr();
        }
        return (unsafe {
            let _coord: u32 = (unsafe { self.Center_Coord() });
            let _maxsize: i32 =
                (*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class) })).Size;
            Coord_Spillage_List_66(_coord, _maxsize)
        });
    }
}
impl AnimClass {
    unsafe fn Occupy_List(&self, _a0: bool) -> *const i16 {
        ();
        ();
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut _simple_124)).as_mut_ptr())
            .cast_const();
    }
}
impl AnimClass {
    pub unsafe fn Init() {
        (unsafe {
            AnimPoolClass::Free_All(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_106)),
            )
        });
    }
}
impl AnimClass {
    pub unsafe fn operator_new_5(mut _a0: usize) -> *mut ::libc::c_void {
        let mut ptr: *mut ::libc::c_void = (unsafe {
            AnimPoolClass::Allocate(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_106)),
            )
        });
        if !((ptr).is_null()) {
            (unsafe { AbstractClass::Set_Active(&raw mut (*(ptr as *mut AnimClass))) });
        } else {
            (unsafe { GlyphX_Debug_Print_132(c"AnimClass::operator new FAILED".as_ptr()) });
        }
        return (ptr);
    }
}
impl AnimClass {
    pub unsafe fn operator_delete(mut ptr: *mut ::libc::c_void) {
        if !((ptr).is_null()) {
            (*(ptr as *mut AnimClass)).IsActive = (false as u32);
        }
        (unsafe {
            AnimPoolClass::Free(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_106)),
                (ptr as *mut AnimClass),
            )
        });
    }
}
impl AnimClass {}
impl DestructibleUnsafe for AnimClass {
    unsafe fn destroy(this: *mut Self) {
        ();
        ();
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_72)) {
            if (unsafe { Target_Legal_121((*this).xObject) })
                && (!((unsafe { As_Object_123((*this).xObject, true) }).is_null()))
            {
                let to: *mut ObjectClass = (unsafe { As_Object_123((*this).xObject, true) });
                (unsafe {
                    let _object: *const ObjectClass = this;
                    let _layer: LayerType = (unsafe { (*(this).cast_const()).In_Which_Layer() });
                    DisplayClass::Remove(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_84)),
                        _object,
                        _layer,
                    )
                });
                let index: i32 = 0_i32;
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        AnimPoolClass::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_106)),
                        )
                    }))
                {
                    'for_body: {
                        if ((unsafe {
                            AnimPoolClass::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Anims_106,
                                )),
                                index,
                            )
                        }) != (this))
                            && (((*(unsafe {
                                AnimPoolClass::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Anims_106,
                                    )),
                                    index,
                                )
                            }))
                            .xObject)
                                == ((*this).xObject))
                        {
                            break 'loop_;
                        }
                    }
                    index.postfix_inc();
                }
                if ((index)
                    == (unsafe {
                        AnimPoolClass::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_106)),
                        )
                    }))
                {
                    (unsafe { ObjectClass::Fire_Out(&raw mut (*to)) });
                    if (((unsafe { ObjectClass::In_Which_Layer(&raw const (*(to).cast_const())) })
                        as i32)
                        == (LayerType_LAYER_GROUND as i32))
                    {
                        (unsafe { ObjectClass::Mark(&raw mut (*to), MarkType_MARK_OVERLAP_UP) });
                    }
                    (*to).IsAnimAttached = (false as u32);
                    if (((unsafe { ObjectClass::In_Which_Layer(&raw const (*(to).cast_const())) })
                        as i32)
                        == (LayerType_LAYER_GROUND as i32))
                    {
                        (unsafe { ObjectClass::Mark(&raw mut (*to), MarkType_MARK_OVERLAP_DOWN) });
                    }
                }
                (*this).Coord = (unsafe {
                    Coord_Add_34(
                        (unsafe { ObjectClass::Center_Coord(&raw const (*(to).cast_const())) }),
                        (*this).Coord,
                    )
                });
                (*this).xObject = (0 as i32);
            }
            (unsafe { ObjectClass::Limbo(this) });
        }
        (*this).xObject = (0 as i32);
        (unsafe {
            CCPtr_AnimTypeClass_::operator_assign_10(&raw mut (*this).Class, std::ptr::null_mut())
        });
        (*this).ID = -1_i32;
    }
}
impl AnimClass {
    unsafe fn AI(&mut self) {
        ();
        ();
        (unsafe {
            let _cell: i16 = (unsafe { Coord_Cell_49((unsafe { self.Center_Coord() })) });
            let _list: *const i16 = (unsafe { self.Overlap_List() });
            DisplayClass::Refresh_Cells(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_84)),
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
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_84)),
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
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_84)),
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
            let ft: FILETIME = <FILETIME>::default();
            (unsafe { GetSystemTimeAsFileTime_130((&mut ft as *mut FILETIME)) });
            let now: u64 =
                (ft.dwLowDateTime as u64).wrapping_add(((ft.dwHighDateTime as u64) << (32_u64)));
            if ((now) >= (self.KillTime)) {
                self.IsToDelete = (true as u32);
            }
        }
        if (self.IsToDelete != 0) {
            {
                let __p = (self as *mut AnimClass);
                if !__p.is_null() {
                    DestructibleUnsafe::destroy(__p);
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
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
            if (unsafe { StageClass::Graphic_Logic((self as *mut AnimClass)) }) {
                let stage: i32 = (unsafe { StageClass::Fetch_Stage((self as *mut AnimClass)) });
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
                        let _rvalue: *const fixed = &(*(unsafe {
                            CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .Damage;
                        fixed::operator_add_assign(&raw mut self.Accum, _rvalue)
                    });
                    if (unsafe { fixed::operator_ge_8(&raw const self.Accum, 1) }) {
                        let damage: i32 =
                            ((unsafe { fixed::to_u32(&raw const self.Accum) }) as i32);
                        (unsafe {
                            let mut _rvalue: fixed = <fixed>::zero_init();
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
                                {
                                    let __p =
                                        (unsafe { As_Animation_122(self.VirtualAnimTarget, true) });
                                    if !__p.is_null() {
                                        DestructibleUnsafe::destroy(__p);
                                        ::std::mem::drop(Box::from_raw(__p))
                                    }
                                };
                            }
                            {
                                let __p = (self as *mut AnimClass);
                                if !__p.is_null() {
                                    DestructibleUnsafe::destroy(__p);
                                    ::std::mem::drop(Box::from_raw(__p))
                                }
                            };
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
                            StageClass::Set_Stage((self as *mut AnimClass), _stage)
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
                                    {
                                        let __p = (self as *mut AnimClass);
                                        if !__p.is_null() {
                                            DestructibleUnsafe::destroy(__p);
                                            ::std::mem::drop(Box::from_raw(__p))
                                        }
                                    };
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
                                    {
                                        let __p = (self as *mut AnimClass);
                                        if !__p.is_null() {
                                            DestructibleUnsafe::destroy(__p);
                                            ::std::mem::drop(Box::from_raw(__p))
                                        }
                                    };
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
impl AnimClass {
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
        (unsafe { ObjectClass::Limbo(this) });
        (*this).xObject = (unsafe { AbstractClass::As_Target(&raw const (*obj)) });
        (unsafe {
            let _coord: u32 = (*this).Coord;
            ObjectClass::Unlimbo(this, _coord, (anon_16_DIR_N as u8))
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
}
impl AnimClass {
    pub unsafe fn Sort_Above(this: *mut Self, mut target: i32) {
        (*this).SortTarget = target;
    }
}
impl AnimClass {
    unsafe fn In_Which_Layer(&self) -> LayerType {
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
}
impl AnimClass {
    unsafe fn Start(this: *mut Self) {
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
}
impl AnimClass {
    unsafe fn Middle(this: *mut Self) {
        ();
        ();
        let mut cell: i16 =
            (unsafe { Coord_Cell_49((unsafe { (*(this).cast_const()).Center_Coord() })) });
        let mut cellptr: *mut CellClass = (&mut (*(unsafe {
            MapClass::operator_index_4(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_84)),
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
                let __p: *mut SmudgeClass = Box::leak(Box::new(<SmudgeClass>::zero_init()));
                SmudgeClass::construct_2(
                    __p,
                    (unsafe {
                        Random_Pick_53(SmudgeType_SMUDGE_SCORCH1, SmudgeType_SMUDGE_SCORCH6)
                    }),
                    (unsafe { (*(this).cast_const()).Center_Coord() }),
                );
                __p
            };
        }
        if ((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .IsCraterForming
            != 0)
        {
            (unsafe { CellClass::Reduce_Tiberium(&raw mut (*cellptr), 6) });
            {
                let __p: *mut SmudgeClass = Box::leak(Box::new(<SmudgeClass>::zero_init()));
                SmudgeClass::construct_2(
                    __p,
                    SmudgeType_SMUDGE_CRATER1,
                    (unsafe { (*(this).cast_const()).Center_Coord() }),
                );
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
                        let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                        AnimClass::construct_3(
                            __p,
                            AnimType_ANIM_FIRE_SMALL,
                            (unsafe {
                                MapClass::Closest_Free_Spot(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_84,
                                    )),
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
                            ((unsafe { Random_Pick_52(1, 2) }) as libc::c_char),
                        );
                        __p
                    };
                    if (unsafe { Percent_Chance_134(50) }) {
                        {
                            let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                            AnimClass::construct_3(
                                __p,
                                AnimType_ANIM_FIRE_SMALL,
                                (unsafe {
                                    MapClass::Closest_Free_Spot(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_84,
                                        )),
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
                                ((unsafe { Random_Pick_52(1, 2) }) as libc::c_char),
                            );
                            __p
                        };
                    }
                    if (unsafe { Percent_Chance_134(50) }) {
                        {
                            let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                            AnimClass::construct_3(
                                __p,
                                AnimType_ANIM_FIRE_MED,
                                (unsafe {
                                    MapClass::Closest_Free_Spot(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_84,
                                        )),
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
                                ((unsafe { Random_Pick_52(1, 2) }) as libc::c_char),
                            );
                            __p
                        };
                    }
                    break 'switch;
                }
                __v if __v == (AnimType_ANIM_FIRE_MED as i32)
                    || __v == (AnimType_ANIM_FIRE_MED2 as i32) =>
                {
                    newanim = {
                        let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                        AnimClass::construct_3(
                            __p,
                            AnimType_ANIM_FIRE_SMALL,
                            (unsafe { (*(this).cast_const()).Center_Coord() }),
                            0_u8,
                            ((unsafe { Random_Pick_52(1, 2) }) as libc::c_char),
                        );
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
}
impl AnimClass {
    unsafe fn Chain(this: *mut Self) {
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
                (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_112)) = ((*(unsafe {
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
                (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_112)) = false;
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
                    .Loops as libc::c_char);
            (*this).Accum = {
                let mut __v: fixed = <fixed>::zero_init();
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
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Options_117,
                            )),
                            (*(unsafe {
                                CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class)
                            }))
                            .Delay,
                        )
                    });
                    StageClass::Set_Rate(this, _rate)
                });
            } else {
                (unsafe {
                    let _rate: i32 = (*(unsafe {
                        CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class)
                    }))
                    .Delay;
                    StageClass::Set_Rate(this, _rate)
                });
            }
            (unsafe {
                let _stage: i32 =
                    (*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const (*this).Class) }))
                        .Start;
                StageClass::Set_Stage(this, _stage)
            });
            (unsafe { AnimClass::Start(this) });
        }
    }
}
impl AnimClass {
    unsafe fn Detach(&mut self, target: i32, all: bool) {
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
                    let _object: *const ObjectClass = (self as *mut AnimClass);
                    let _layer: LayerType = (unsafe { self.In_Which_Layer() });
                    DisplayClass::Remove(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_84)),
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
}
impl AnimClass {
    pub unsafe fn Do_Atom_Damage(mut ownerhouse: HousesType, mut cell: i16) {
        let mut building: *mut BuildingClass = std::ptr::null_mut();
        let mut backup: *mut TechnoClass = std::ptr::null_mut();
        if ((ownerhouse as i32) != (HousesType_HOUSE_NONE as i32)) {
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        LogicStub::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_85)),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut ObjectClass = (unsafe {
                            LogicStub::operator_index(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Logic_85,
                                )),
                                index,
                            )
                        });
                        if ((!((obj).is_null()))
                            && (unsafe {
                                ObjectClass::Is_Techno(&raw const (*(obj).cast_const()))
                            }))
                            && (((unsafe { AbstractClass::Owner(&raw const (*obj)) }) as i32)
                                == (ownerhouse as i32))
                        {
                            backup = (obj as *mut TechnoClass);
                            if (((unsafe { AbstractClass::What_Am_I(&raw const (*obj)) }) as i32)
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
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Type as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {
            radius = 4;
            rawdamage = (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_74)).AtomDamage;
        } else {
            radius = 3;
            rawdamage =
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_74)).AtomDamage) / (5));
        }
        (unsafe {
            Wide_Area_Damage_135(
                (unsafe { Cell_Coord_30(cell) }),
                ((radius) * (256)),
                rawdamage,
                building,
                WarheadType_WARHEAD_FIRE,
            )
        });
        (unsafe { Shake_The_Screen_136(3) });
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_75)).Type as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {}
    }
}
impl AnimClass {
    unsafe fn Set_Owner(&mut self, owner: HousesType) {
        self.OwnerHouse = owner;
        if (unsafe { Target_Legal_121(self.VirtualAnimTarget) }) {
            (unsafe {
                (*(unsafe { As_Animation_122(self.VirtualAnimTarget, true) })).Set_Owner(owner)
            });
        }
    }
}
impl AnimClass {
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
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
impl CCPtr_AnimTypeClass_ {
    pub unsafe fn construct_2(this: *mut Self, mut ptr: *mut AnimTypeClass) {
        (&raw mut (*this).Ptr).write(ptr);
    }
}
impl SmudgeClass {
    pub unsafe fn construct_2(this: *mut Self, mut type_: SmudgeType, mut coord: u32) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).Coord).write(coord);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CtorCalls_109)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LastType_110)) = type_;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LastCoord_111)) = coord;
    }
}
pub static mut Frame_71: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut GameActive_72: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut ScenarioInit_73: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut RandomPickCalls_51: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Rule_74: std::cell::LazyCell<RulesStub> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: RulesStub = <RulesStub>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Session_75: std::cell::LazyCell<SessionStub> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: SessionStub = <SessionStub>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut PlayerPtr_76: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut Map_84: std::cell::LazyCell<MapClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: MapClass = <MapClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Logic_85: std::cell::LazyCell<LogicStub> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: LogicStub = <LogicStub>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut StubMapCells_79: std::cell::LazyCell<[CellClass; 16384]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16384, _>(|_| {
            let mut __v: CellClass = <CellClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut FadingShade_80: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 256] });
pub static mut UnitShadow_81: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 256] });
pub static mut TranslucentTable_82: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 256] });
pub static mut WhiteTranslucentTable_83: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 256] });
pub static mut BodyShape_88: std::cell::LazyCell<[i16; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16; 32] });
pub static mut DrawShapeCalls_90: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawShapeLastX_91: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawShapeLastY_92: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawShapeLastNum_93: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawShapeLastWindow_94: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawShapeLastFlags_95: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawShapeLastShape_96: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut DrawShapeLastFading_97: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut DrawShapeLastGhost_98: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut DrawShapeLastObj_99: std::cell::LazyCell<*const ObjectClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut ExplosionCalls_100: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ExplosionLastCoord_101: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut ExplosionLastStrength_102: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ExplosionLastWarhead_103: std::cell::LazyCell<WarheadType> =
    std::cell::LazyCell::new(|| unsafe { WarheadType_WARHEAD_NONE });
pub static mut ExplosionLastSource_104: std::cell::LazyCell<*mut TechnoClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut GlyphXPrintCalls_105: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ShortenCalls_137: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ExplosionVictim_138: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut CombatAnimFixture_139: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 });
pub static mut ANIM_POOL_SLOTS_140: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 32 });
pub static mut AnimStorage_141: std::cell::LazyCell<[[u8; 264]; 32]> =
    std::cell::LazyCell::new(|| unsafe { [[0_u8; 264]; 32] });
pub static mut AnimSlotUsed_142: std::cell::LazyCell<[bool; 32]> =
    std::cell::LazyCell::new(|| unsafe { [false; 32] });
pub unsafe fn Anim_Slot_Index_143(mut ptr: *const AnimClass) -> i32 {
    if (ptr).is_null() {
        return (-1_i32);
    }
    let mut raw_: *const u8 = (ptr as *const u8);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut ANIM_POOL_SLOTS_140)))
        {
            'for_body: {
                if ((raw_)
                    == (((*std::cell::LazyCell::force_mut(&mut *&raw mut AnimStorage_141))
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
pub static mut BulletTypeSlots_144: std::cell::LazyCell<[BulletTypeClass; 32]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 32, _>(|_| {
            let mut __v: BulletTypeClass = <BulletTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut AnimTypeSlots_145: std::cell::LazyCell<[AnimTypeClass; 130]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 130, _>(|_| {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut OverlayTypeSlots_146: std::cell::LazyCell<[OverlayTypeClass; 64]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut FixtureRegistry_147: std::cell::LazyCell<[*mut ObjectClass; 128]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 128] });
pub static mut FixtureRegistryCount_148: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
impl AnimPoolClass {
    pub unsafe fn ID(this: *const Self, mut ptr: *const AnimClass) -> i32 {
        let mut slot: i32 = (unsafe { Anim_Slot_Index_143(ptr) });
        return (if ((slot) < (0)) { 0 } else { ((slot) + (1)) });
    }
}
impl AnimPoolClass {
    pub unsafe fn Allocate(this: *mut Self) -> *mut ::libc::c_void {
        (*this).AllocateCalls.postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*std::cell::LazyCell::force_mut(&mut *&raw mut ANIM_POOL_SLOTS_140)))
            {
                'for_body: {
                    if !((*std::cell::LazyCell::force_mut(&mut *&raw mut AnimSlotUsed_142))
                        [(i) as usize])
                    {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut AnimSlotUsed_142))
                            [(i) as usize] = true;
                        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut AnimStorage_141))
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
                < (*std::cell::LazyCell::force_mut(&mut *&raw mut ANIM_POOL_SLOTS_140)))
            {
                'for_body: {
                    if (*std::cell::LazyCell::force_mut(&mut *&raw mut AnimSlotUsed_142))
                        [(i) as usize]
                    {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut AnimSlotUsed_142))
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
        let mut slot: i32 = (unsafe { Anim_Slot_Index_143((ptr).cast_const()) });
        if ((slot) >= (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut AnimSlotUsed_142))[(slot) as usize] =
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
                < (*std::cell::LazyCell::force_mut(&mut *&raw mut ANIM_POOL_SLOTS_140)))
            {
                'for_body: {
                    if (*std::cell::LazyCell::force_mut(&mut *&raw mut AnimSlotUsed_142))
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
                < (*std::cell::LazyCell::force_mut(&mut *&raw mut ANIM_POOL_SLOTS_140)))
            {
                'for_body: {
                    if (*std::cell::LazyCell::force_mut(&mut *&raw mut AnimSlotUsed_142))
                        [(i) as usize]
                    {
                        if ((seen) == (index)) {
                            return ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut AnimStorage_141,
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
pub static mut Anims_106: std::cell::LazyCell<AnimPoolClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimPoolClass = <AnimPoolClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
impl AnimTypeClass {
    pub unsafe fn As_Reference(mut type_: AnimType) -> *mut AnimTypeClass {
        let mut idx: i32 = ((type_ as i32) + (1));
        if ((idx) < (0)) {
            idx = 0;
        }
        if ((idx) >= (130)) {
            idx = 129;
        }
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut AnimTypeSlots_145))
            [(idx) as usize]);
    }
}
pub unsafe fn AnimStub_TypeSlot_149(mut type_: i32) -> *mut AnimTypeClass {
    let mut idx: i32 = ((type_) + (1));
    if ((idx) < (0)) || ((idx) >= (130)) {
        return std::ptr::null_mut();
    }
    return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut AnimTypeSlots_145))[(idx) as usize]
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
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypeSlots_146))
            [(idx) as usize]);
    }
}
pub unsafe fn BulletStub_OverlaySlot_150(mut type_: i32) -> *mut OverlayTypeClass {
    let mut idx: i32 = ((type_) + (1));
    if ((idx) < (0)) || ((idx) >= (64)) {
        return std::ptr::null_mut();
    }
    return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypeSlots_146))
        [(idx) as usize] as *mut OverlayTypeClass);
}
pub unsafe fn Stub_RegisterObject_151(mut obj: *mut ObjectClass) {
    if (obj).is_null() {
        return;
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i)
            < (*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistryCount_148)))
        {
            'for_body: {
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistry_147))
                    [(i) as usize])
                    == (obj))
                {
                    return;
                }
            }
            i.postfix_inc();
        }
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistryCount_148)) < (128)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistry_147))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistryCount_148))
                .postfix_inc()) as usize] = obj;
    }
}
pub unsafe fn Stub_UnregisterObject_152(mut obj: *mut ObjectClass) {
    {
        let mut i: i32 = 0;
        'loop_: while ((i)
            < (*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistryCount_148)))
        {
            'for_body: {
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistry_147))
                    [(i) as usize])
                    == (obj))
                {
                    {
                        let mut j: i32 = ((i) + (1));
                        'loop_: while ((j)
                            < (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut FixtureRegistryCount_148,
                            )))
                        {
                            'for_body: {
                                (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut FixtureRegistry_147,
                                ))[((j) - (1)) as usize] = (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut FixtureRegistry_147,
                                ))[(j) as usize];
                            }
                            j.postfix_inc();
                        }
                    }
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistryCount_148))
                        .postfix_dec();
                    return;
                }
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn Stub_ResetRegistry_153() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistryCount_148)) = 0;
}
pub unsafe fn Registry_Find_154(mut target: i32) -> *mut ObjectClass {
    let mut kind: RTTIType = (unsafe { Target_Kind_7(target) });
    let mut val: i32 = ((unsafe { Target_Value_8(target) }) as i32);
    {
        let mut i: i32 = 0;
        'loop_: while ((i)
            < (*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistryCount_148)))
        {
            'for_body: {
                let mut obj: *mut ObjectClass =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistry_147))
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
            && ((val) <= (*std::cell::LazyCell::force_mut(&mut *&raw mut ANIM_POOL_SLOTS_140)))
        {
            return ((*std::cell::LazyCell::force_mut(&mut *&raw mut AnimStorage_141))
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeCalls_90)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastObj_99)) = object;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastShape_96)) = shapefile;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastNum_93)) = shapenum;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastX_91)) = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastY_92)) = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastWindow_94)) = (window as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastFlags_95)) = flags;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastFading_97)) = fadingdata;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastGhost_98)) = ghostdata;
}
pub unsafe fn Explosion_Damage_159(
    mut coord: u32,
    mut strength: i32,
    mut source: *mut TechnoClass,
    mut warhead: WarheadType,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ExplosionCalls_100)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ExplosionLastCoord_101)) = coord;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ExplosionLastStrength_102)) = strength;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ExplosionLastSource_104)) = source;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ExplosionLastWarhead_103)) = warhead;
    if !((*std::cell::LazyCell::force_mut(&mut *&raw mut ExplosionVictim_138)).is_null()) {
        (*((*std::cell::LazyCell::force_mut(&mut *&raw mut ExplosionVictim_138))
            as *mut ObjectClass))
            .IsActive = (false as u32);
    }
}
pub unsafe fn Combat_Anim_160(
    mut damage: i32,
    mut warhead: WarheadType,
    mut land: LandType,
) -> AnimType {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut CombatAnimFixture_139)) as AnimType);
}
pub unsafe fn GlyphX_Debug_Print_132(mut message: *const libc::c_char) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GlyphXPrintCalls_105)).postfix_inc();
}
pub unsafe fn BulletStub_SetExplosionVictim_161(mut victim: *mut ::libc::c_void) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ExplosionVictim_138)) = victim;
}
pub unsafe fn BulletStub_SetCombatAnim_162(mut anim: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CombatAnimFixture_139)) = anim;
}
pub static mut GameSpeed_113: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut IsTheaterShape_112: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Options_117: std::cell::LazyCell<OptionsClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: OptionsClass = <OptionsClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut ColorRemaps_118: std::cell::LazyCell<[ColorRemapClass; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: ColorRemapClass = <ColorRemapClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut HousePointerFixture_163: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
impl HouseClass {
    pub unsafe fn As_Pointer(mut house: HousesType) -> *mut HouseClass {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut HousePointerFixture_163));
    }
}
pub static mut SoundEffectCalls_164: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SoundLastSound_165: std::cell::LazyCell<VocType> =
    std::cell::LazyCell::new(|| unsafe { VocType_VOC_NONE });
pub static mut SoundLastCoord_166: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub unsafe fn Sound_Effect_133(mut sound: VocType, mut coord: u32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SoundEffectCalls_164)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SoundLastSound_165)) = sound;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SoundLastCoord_166)) = coord;
}
pub static mut PercentChanceCalls_167: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PercentChanceLast_168: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PercentChanceFixture_169: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub unsafe fn Percent_Chance_134(mut percent: i32) -> bool {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PercentChanceCalls_167)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PercentChanceLast_168)) = percent;
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut PercentChanceFixture_169));
}
pub static mut ShakeScreenCalls_170: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ShakeScreenLast_171: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn Shake_The_Screen_136(mut intensity: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ShakeScreenCalls_170)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ShakeScreenLast_171)) = intensity;
}
pub static mut WideAreaCalls_172: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut WideAreaLastCoord_173: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut WideAreaLastRadius_174: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut WideAreaLastDamage_175: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut WideAreaLastSource_176: std::cell::LazyCell<*mut TechnoClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut WideAreaLastWarhead_177: std::cell::LazyCell<WarheadType> =
    std::cell::LazyCell::new(|| unsafe { WarheadType_WARHEAD_NONE });
pub unsafe fn Wide_Area_Damage_135(
    mut coord: u32,
    mut radius: i32,
    mut damage: i32,
    mut source: *mut TechnoClass,
    mut warhead: WarheadType,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WideAreaCalls_172)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WideAreaLastCoord_173)) = coord;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WideAreaLastRadius_174)) = radius;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WideAreaLastDamage_175)) = damage;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WideAreaLastSource_176)) = source;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WideAreaLastWarhead_177)) = warhead;
}
pub static mut BuildFrameCountCalls_178: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut BuildFrameCountFixture_179: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn Get_Build_Frame_Count_120(mut shape: *const ::libc::c_void) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildFrameCountCalls_178)).postfix_inc();
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildFrameCountFixture_179));
}
pub static mut BuildFrameHeightCalls_180: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut BuildFrameHeightFixture_181: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn Get_Build_Frame_Height_128(mut shape: *const ::libc::c_void) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildFrameHeightCalls_180)).postfix_inc();
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildFrameHeightFixture_181));
}
pub static mut FileTimeCalls_182: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut FileTimeLowFixture_183: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut FileTimeHighFixture_184: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub unsafe fn GetSystemTimeAsFileTime_130(mut ft: *mut FILETIME) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FileTimeCalls_182)).postfix_inc();
    (*ft).dwLowDateTime = (*std::cell::LazyCell::force_mut(&mut *&raw mut FileTimeLowFixture_183));
    (*ft).dwHighDateTime =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FileTimeHighFixture_184));
}
pub static mut SMUDGE_POOL_SLOTS_185: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 32 });
pub static mut SmudgeStorage_186: std::cell::LazyCell<[[u8; 8]; 32]> =
    std::cell::LazyCell::new(|| unsafe { [[0_u8; 8]; 32] });
pub static mut SmudgeSlotUsed_187: std::cell::LazyCell<[bool; 32]> =
    std::cell::LazyCell::new(|| unsafe { [false; 32] });
pub static mut AllocateCalls_107: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut FreeCalls_108: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CtorCalls_109: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut LastType_110: std::cell::LazyCell<SmudgeType> =
    std::cell::LazyCell::new(|| unsafe { SmudgeType_SMUDGE_NONE });
pub static mut LastCoord_111: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
impl SmudgeClass {}
impl SmudgeClass {
    pub unsafe fn operator_new(mut _a0: usize) -> *mut ::libc::c_void {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut AllocateCalls_107)).postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*std::cell::LazyCell::force_mut(&mut *&raw mut SMUDGE_POOL_SLOTS_185)))
            {
                'for_body: {
                    if !((*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeSlotUsed_187))
                        [(i) as usize])
                    {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeSlotUsed_187))
                            [(i) as usize] = true;
                        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeStorage_186))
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
impl SmudgeClass {
    pub unsafe fn operator_delete(mut ptr: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FreeCalls_108)).postfix_inc();
        if (ptr).is_null() {
            return;
        }
        let mut raw_: *const u8 = (ptr as *const u8);
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*std::cell::LazyCell::force_mut(&mut *&raw mut SMUDGE_POOL_SLOTS_185)))
            {
                'for_body: {
                    if ((raw_)
                        == (((*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeStorage_186))
                            [(i) as usize]
                            .as_mut_ptr())
                        .cast_const()))
                    {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeSlotUsed_187))
                            [(i) as usize] = false;
                    }
                }
                i.postfix_inc();
            }
        }
    }
}
impl SmudgeClass {
    pub unsafe fn Reset() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut AllocateCalls_107)) = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FreeCalls_108)) = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CtorCalls_109)) = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LastType_110)) = SmudgeType_SMUDGE_NONE;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LastCoord_111)) = 0_u32;
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*std::cell::LazyCell::force_mut(&mut *&raw mut SMUDGE_POOL_SLOTS_185)))
            {
                'for_body: {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeSlotUsed_187))
                        [(i) as usize] = false;
                }
                i.postfix_inc();
            }
        }
    }
}
impl SmudgeClass {
    pub unsafe fn LiveCount() -> i32 {
        let mut n: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*std::cell::LazyCell::force_mut(&mut *&raw mut SMUDGE_POOL_SLOTS_185)))
            {
                'for_body: {
                    if (*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeSlotUsed_187))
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
impl AnimTypeHeap {
    pub unsafe fn Ptr(this: *const Self, mut id: i32) -> CCPtr_AnimTypeClass_ {
        let mut idx: i32 = ((id) + (1));
        if ((idx) < (0)) || ((idx) >= (130)) {
            return ({
                let mut __v: CCPtr_AnimTypeClass_ = <CCPtr_AnimTypeClass_>::zero_init();
                CCPtr_AnimTypeClass_::construct_2(&raw mut __v, std::ptr::null_mut());
                __v
            });
        }
        return ({
            let mut __v: CCPtr_AnimTypeClass_ = <CCPtr_AnimTypeClass_>::zero_init();
            CCPtr_AnimTypeClass_::construct_2(
                &raw mut __v,
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut AnimTypeSlots_145))
                    [(idx) as usize] as *mut AnimTypeClass),
            );
            __v
        });
    }
}
pub static mut AnimTypes_119: std::cell::LazyCell<AnimTypeHeap> =
    std::cell::LazyCell::new(|| unsafe { <AnimTypeHeap>::default() });
impl DefaultConstructibleUnsafe for CCPtr_AnimTypeClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("CCPtr_AnimTypeClass_::default_constructor is never defined")
    }
}
unsafe impl ObjectClass for AnimClass {
    unsafe fn Set_Owner(&mut self, owner: HousesType) {
        self.OwnerHouse = owner;
        if (unsafe { Target_Legal_121(self.VirtualAnimTarget) }) {
            (unsafe {
                (*(unsafe { As_Animation_122(self.VirtualAnimTarget, true) })).Set_Owner(owner)
            });
        }
    }
    unsafe fn Owner(&self) -> HousesType {
        return self.OwnerHouse;
    }
    unsafe fn Can_Place_Here(&self, _a0: u32) -> bool {
        return true;
    }
    unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        ();
        ();
        if (unsafe { ObjectClass::Mark((self as *mut AnimClass), mark) }) {
            (unsafe {
                let _cell: i16 = (unsafe { Coord_Cell_49((unsafe { self.Center_Coord() })) });
                let _list: *const i16 = (unsafe { self.Overlap_List() });
                DisplayClass::Refresh_Cells(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_84)),
                    _cell,
                    _list,
                )
            });
            return (true);
        }
        return (false);
    }
    unsafe fn Render(&self, forced: bool) -> bool {
        ();
        ();
        if (self.Delay != 0) {
            return (false);
        }
        if (*(unsafe {
            MapClass::operator_index_2(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_84)),
                (unsafe { self.Center_Coord() }),
            )
        }))
        .IsVisible
        {
            self.IsToDisplay = (true as u32);
        }
        return (unsafe { ObjectClass::Render((self as *const AnimClass).cast_const(), forced) });
    }
    unsafe fn Center_Coord(&self) -> u32 {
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
    unsafe fn Sort_Y(&self) -> u32 {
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
    unsafe fn In_Which_Layer(&self) -> LayerType {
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
    unsafe fn Class_Of(&self) -> *const ObjectTypeClass {
        return &(*(unsafe { CCPtr_AnimTypeClass_::operator_deref(&raw const self.Class) }));
    }
    unsafe fn Occupy_List(&self, _a0: bool) -> *const i16 {
        ();
        ();
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut _simple_124)).as_mut_ptr())
            .cast_const();
    }
    unsafe fn Overlap_List(&self) -> *const i16 {
        ();
        ();
        if (self.IsToDelete != 0) {
            return (*std::cell::LazyCell::force_mut(&mut *&raw mut _list_127)).as_ptr();
        }
        if (((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class) })).Type
            as i32)
            == (AnimType_ANIM_ATOM_BLAST as i32))
        {
            return (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlapAtom_125)).as_ptr();
        }
        if (((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class) })).Type
            as i32)
            == (AnimType_ANIM_FLAG as i32))
        {
            return (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlapFlag_126)).as_ptr();
        }
        return (unsafe {
            let _coord: u32 = (unsafe { self.Center_Coord() });
            let _maxsize: i32 =
                (*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class) })).Size;
            Coord_Spillage_List_66(_coord, _maxsize)
        });
    }
    unsafe fn Draw_It(&self, x: i32, y: i32, window: WindowNumberType) {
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
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_112)) =
                ((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class) }))
                    .IsTheater
                    != 0);
            let shapefile: *const ::libc::c_void =
                (unsafe { ObjectClass::Get_Image_Data((self as *const AnimClass)) });
            if !((shapefile).is_null()) {
                let transtable: *const ::libc::c_void = std::ptr::null();
                let shapenum: i32 =
                    (((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class) }))
                        .Start)
                        + (unsafe { StageClass::Fetch_Stage((self as *const AnimClass)) }));
                let remap: *const ::libc::c_void = std::ptr::null();
                let flags: i32 = ((32) | (16));
                let alt: bool = false;
                let width: i32 = 0;
                let height: i32 = 0;
                'switch: {
                    match {
                        ((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class) }))
                            .Type as i32)
                    } {
                        __v if __v == (AnimType_ANIM_ATOM_BLAST as i32) => {
                            transtable =
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut UnitShadow_81))
                                    .as_mut_ptr()
                                    as *const ::libc::c_void);
                            break 'switch;
                        }
                        __v if __v == (AnimType_ANIM_FLAG as i32) => {
                            x += (((24) / (2)) - (2));
                            y += ((((3) * (24)) / (4))
                                - (unsafe { Get_Build_Frame_Height_128(shapefile) }));
                            transtable =
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut UnitShadow_81))
                                    .as_mut_ptr()
                                    as *const ::libc::c_void);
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
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut WhiteTranslucentTable_83))
                            .as_mut_ptr() as *const ::libc::c_void);
                }
                if ((transtable).is_null())
                    && ((*(unsafe { CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class) }))
                        .IsTranslucent
                        != 0)
                {
                    transtable =
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut TranslucentTable_82))
                            .as_mut_ptr() as *const ::libc::c_void);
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
                        remap = (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_118))
                            [(PlayerColorType_PCOLOR_GOLD) as usize]
                            .RemapTable;
                    }
                }
                if !((transtable).is_null()) {
                    flags = ((flags) | (4096));
                }
                if ((window as i32) == (WindowNumberType_WINDOW_VIRTUAL as i32))
                    || ((unsafe { StageClass::Fetch_Stage((self as *const AnimClass)) })
                        < ((*(unsafe {
                            CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .Stages))
                {
                    (unsafe {
                        let _object: *const ObjectClass = (self as *const AnimClass);
                        let _virtualscale: i32 = (*(unsafe {
                            CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .VirtualScale;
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
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_112)) = false;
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
    unsafe fn AI(&mut self) {
        ();
        ();
        (unsafe {
            let _cell: i16 = (unsafe { Coord_Cell_49((unsafe { self.Center_Coord() })) });
            let _list: *const i16 = (unsafe { self.Overlap_List() });
            DisplayClass::Refresh_Cells(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_84)),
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
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_84)),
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
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_84)),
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
            let ft: FILETIME = <FILETIME>::default();
            (unsafe { GetSystemTimeAsFileTime_130((&mut ft as *mut FILETIME)) });
            let now: u64 =
                (ft.dwLowDateTime as u64).wrapping_add(((ft.dwHighDateTime as u64) << (32_u64)));
            if ((now) >= (self.KillTime)) {
                self.IsToDelete = (true as u32);
            }
        }
        if (self.IsToDelete != 0) {
            {
                let __p = (self as *mut AnimClass);
                if !__p.is_null() {
                    DestructibleUnsafe::destroy(__p);
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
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
            if (unsafe { StageClass::Graphic_Logic((self as *mut AnimClass)) }) {
                let stage: i32 = (unsafe { StageClass::Fetch_Stage((self as *mut AnimClass)) });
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
                        let _rvalue: *const fixed = &(*(unsafe {
                            CCPtr_AnimTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .Damage;
                        fixed::operator_add_assign(&raw mut self.Accum, _rvalue)
                    });
                    if (unsafe { fixed::operator_ge_8(&raw const self.Accum, 1) }) {
                        let damage: i32 =
                            ((unsafe { fixed::to_u32(&raw const self.Accum) }) as i32);
                        (unsafe {
                            let mut _rvalue: fixed = <fixed>::zero_init();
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
                                {
                                    let __p =
                                        (unsafe { As_Animation_122(self.VirtualAnimTarget, true) });
                                    if !__p.is_null() {
                                        DestructibleUnsafe::destroy(__p);
                                        ::std::mem::drop(Box::from_raw(__p))
                                    }
                                };
                            }
                            {
                                let __p = (self as *mut AnimClass);
                                if !__p.is_null() {
                                    DestructibleUnsafe::destroy(__p);
                                    ::std::mem::drop(Box::from_raw(__p))
                                }
                            };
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
                            StageClass::Set_Stage((self as *mut AnimClass), _stage)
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
                                    {
                                        let __p = (self as *mut AnimClass);
                                        if !__p.is_null() {
                                            DestructibleUnsafe::destroy(__p);
                                            ::std::mem::drop(Box::from_raw(__p))
                                        }
                                    };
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
                                    {
                                        let __p = (self as *mut AnimClass);
                                        if !__p.is_null() {
                                            DestructibleUnsafe::destroy(__p);
                                            ::std::mem::drop(Box::from_raw(__p))
                                        }
                                    };
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    unsafe fn Detach(&mut self, target: i32, all: bool) {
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
                    let _object: *const ObjectClass = (self as *mut AnimClass);
                    let _layer: LayerType = (unsafe { self.In_Which_Layer() });
                    DisplayClass::Remove(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_84)),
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
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const PRECISION_20);
    std::cell::LazyCell::force(&*&raw const AdjacentCell_36);
    std::cell::LazyCell::force(&*&raw const AdjacentCoord_37);
    std::cell::LazyCell::force(&*&raw const Facing32Table_38);
    std::cell::LazyCell::force(&*&raw const Pixel2Lepton_65);
    std::cell::LazyCell::force(&*&raw const Frame_71);
    std::cell::LazyCell::force(&*&raw const GameActive_72);
    std::cell::LazyCell::force(&*&raw const ScenarioInit_73);
    std::cell::LazyCell::force(&*&raw const RandomPickCalls_51);
    std::cell::LazyCell::force(&*&raw const Rule_74);
    std::cell::LazyCell::force(&*&raw const Session_75);
    std::cell::LazyCell::force(&*&raw const PlayerPtr_76);
    std::cell::LazyCell::force(&*&raw const Map_84);
    std::cell::LazyCell::force(&*&raw const Logic_85);
    std::cell::LazyCell::force(&*&raw const StubMapCells_79);
    std::cell::LazyCell::force(&*&raw const FadingShade_80);
    std::cell::LazyCell::force(&*&raw const UnitShadow_81);
    std::cell::LazyCell::force(&*&raw const TranslucentTable_82);
    std::cell::LazyCell::force(&*&raw const WhiteTranslucentTable_83);
    std::cell::LazyCell::force(&*&raw const BodyShape_88);
    std::cell::LazyCell::force(&*&raw const DrawShapeCalls_90);
    std::cell::LazyCell::force(&*&raw const DrawShapeLastX_91);
    std::cell::LazyCell::force(&*&raw const DrawShapeLastY_92);
    std::cell::LazyCell::force(&*&raw const DrawShapeLastNum_93);
    std::cell::LazyCell::force(&*&raw const DrawShapeLastWindow_94);
    std::cell::LazyCell::force(&*&raw const DrawShapeLastFlags_95);
    std::cell::LazyCell::force(&*&raw const DrawShapeLastShape_96);
    std::cell::LazyCell::force(&*&raw const DrawShapeLastFading_97);
    std::cell::LazyCell::force(&*&raw const DrawShapeLastGhost_98);
    std::cell::LazyCell::force(&*&raw const DrawShapeLastObj_99);
    std::cell::LazyCell::force(&*&raw const ExplosionCalls_100);
    std::cell::LazyCell::force(&*&raw const ExplosionLastCoord_101);
    std::cell::LazyCell::force(&*&raw const ExplosionLastStrength_102);
    std::cell::LazyCell::force(&*&raw const ExplosionLastWarhead_103);
    std::cell::LazyCell::force(&*&raw const ExplosionLastSource_104);
    std::cell::LazyCell::force(&*&raw const GlyphXPrintCalls_105);
    std::cell::LazyCell::force(&*&raw const ShortenCalls_137);
    std::cell::LazyCell::force(&*&raw const ExplosionVictim_138);
    std::cell::LazyCell::force(&*&raw const CombatAnimFixture_139);
    std::cell::LazyCell::force(&*&raw const ANIM_POOL_SLOTS_140);
    std::cell::LazyCell::force(&*&raw const AnimStorage_141);
    std::cell::LazyCell::force(&*&raw const AnimSlotUsed_142);
    std::cell::LazyCell::force(&*&raw const BulletTypeSlots_144);
    std::cell::LazyCell::force(&*&raw const AnimTypeSlots_145);
    std::cell::LazyCell::force(&*&raw const OverlayTypeSlots_146);
    std::cell::LazyCell::force(&*&raw const FixtureRegistry_147);
    std::cell::LazyCell::force(&*&raw const FixtureRegistryCount_148);
    std::cell::LazyCell::force(&*&raw const Anims_106);
    std::cell::LazyCell::force(&*&raw const GameSpeed_113);
    std::cell::LazyCell::force(&*&raw const IsTheaterShape_112);
    std::cell::LazyCell::force(&*&raw const Options_117);
    std::cell::LazyCell::force(&*&raw const ColorRemaps_118);
    std::cell::LazyCell::force(&*&raw const HousePointerFixture_163);
    std::cell::LazyCell::force(&*&raw const SoundEffectCalls_164);
    std::cell::LazyCell::force(&*&raw const SoundLastSound_165);
    std::cell::LazyCell::force(&*&raw const SoundLastCoord_166);
    std::cell::LazyCell::force(&*&raw const PercentChanceCalls_167);
    std::cell::LazyCell::force(&*&raw const PercentChanceLast_168);
    std::cell::LazyCell::force(&*&raw const PercentChanceFixture_169);
    std::cell::LazyCell::force(&*&raw const ShakeScreenCalls_170);
    std::cell::LazyCell::force(&*&raw const ShakeScreenLast_171);
    std::cell::LazyCell::force(&*&raw const WideAreaCalls_172);
    std::cell::LazyCell::force(&*&raw const WideAreaLastCoord_173);
    std::cell::LazyCell::force(&*&raw const WideAreaLastRadius_174);
    std::cell::LazyCell::force(&*&raw const WideAreaLastDamage_175);
    std::cell::LazyCell::force(&*&raw const WideAreaLastSource_176);
    std::cell::LazyCell::force(&*&raw const WideAreaLastWarhead_177);
    std::cell::LazyCell::force(&*&raw const BuildFrameCountCalls_178);
    std::cell::LazyCell::force(&*&raw const BuildFrameCountFixture_179);
    std::cell::LazyCell::force(&*&raw const BuildFrameHeightCalls_180);
    std::cell::LazyCell::force(&*&raw const BuildFrameHeightFixture_181);
    std::cell::LazyCell::force(&*&raw const FileTimeCalls_182);
    std::cell::LazyCell::force(&*&raw const FileTimeLowFixture_183);
    std::cell::LazyCell::force(&*&raw const FileTimeHighFixture_184);
    std::cell::LazyCell::force(&*&raw const SMUDGE_POOL_SLOTS_185);
    std::cell::LazyCell::force(&*&raw const SmudgeStorage_186);
    std::cell::LazyCell::force(&*&raw const SmudgeSlotUsed_187);
    std::cell::LazyCell::force(&*&raw const AllocateCalls_107);
    std::cell::LazyCell::force(&*&raw const FreeCalls_108);
    std::cell::LazyCell::force(&*&raw const CtorCalls_109);
    std::cell::LazyCell::force(&*&raw const LastType_110);
    std::cell::LazyCell::force(&*&raw const LastCoord_111);
    std::cell::LazyCell::force(&*&raw const AnimTypes_119);
}
