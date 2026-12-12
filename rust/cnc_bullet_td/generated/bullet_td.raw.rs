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
pub type HousesType = libc::c_char;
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
pub type BulletType = libc::c_char;
pub const BulletType_BULLET_NONE: BulletType = -1;
pub const BulletType_BULLET_SNIPER: BulletType = 0;
pub const BulletType_BULLET_BULLET: BulletType = 1;
pub const BulletType_BULLET_APDS: BulletType = 2;
pub const BulletType_BULLET_HE: BulletType = 3;
pub const BulletType_BULLET_SSM: BulletType = 4;
pub const BulletType_BULLET_SSM2: BulletType = 5;
pub const BulletType_BULLET_SAM: BulletType = 6;
pub const BulletType_BULLET_TOW: BulletType = 7;
pub const BulletType_BULLET_FLAME: BulletType = 8;
pub const BulletType_BULLET_CHEMSPRAY: BulletType = 9;
pub const BulletType_BULLET_NAPALM: BulletType = 10;
pub const BulletType_BULLET_GRENADE: BulletType = 11;
pub const BulletType_BULLET_LASER: BulletType = 12;
pub const BulletType_BULLET_NUKE_UP: BulletType = 13;
pub const BulletType_BULLET_NUKE_DOWN: BulletType = 14;
pub const BulletType_BULLET_HONEST_JOHN: BulletType = 15;
pub const BulletType_BULLET_SPREADFIRE: BulletType = 16;
pub const BulletType_BULLET_HEADBUTT: BulletType = 17;
pub const BulletType_BULLET_TREXBITE: BulletType = 18;
pub const BulletType_BULLET_COUNT: BulletType = 19;
pub const BulletType_BULLET_FIRST: BulletType = 0;
pub type WarheadType = libc::c_char;
pub const WarheadType_WARHEAD_NONE: WarheadType = -1;
pub const WarheadType_WARHEAD_SA: WarheadType = 0;
pub const WarheadType_WARHEAD_HE: WarheadType = 1;
pub const WarheadType_WARHEAD_AP: WarheadType = 2;
pub const WarheadType_WARHEAD_FIRE: WarheadType = 3;
pub const WarheadType_WARHEAD_LASER: WarheadType = 4;
pub const WarheadType_WARHEAD_PB: WarheadType = 5;
pub const WarheadType_WARHEAD_FIST: WarheadType = 6;
pub const WarheadType_WARHEAD_FOOT: WarheadType = 7;
pub const WarheadType_WARHEAD_HOLLOW_POINT: WarheadType = 8;
pub const WarheadType_WARHEAD_SPORE: WarheadType = 9;
pub const WarheadType_WARHEAD_HEADBUTT: WarheadType = 10;
pub const WarheadType_WARHEAD_FEEDME: WarheadType = 11;
pub const WarheadType_WARHEAD_COUNT: WarheadType = 12;
pub type AnimType = libc::c_char;
pub const AnimType_ANIM_NONE: AnimType = -1;
pub const AnimType_ANIM_FBALL1: AnimType = 0;
pub const AnimType_ANIM_GRENADE: AnimType = 1;
pub const AnimType_ANIM_FRAG1: AnimType = 2;
pub const AnimType_ANIM_FRAG2: AnimType = 3;
pub const AnimType_ANIM_VEH_HIT1: AnimType = 4;
pub const AnimType_ANIM_VEH_HIT2: AnimType = 5;
pub const AnimType_ANIM_VEH_HIT3: AnimType = 6;
pub const AnimType_ANIM_ART_EXP1: AnimType = 7;
pub const AnimType_ANIM_NAPALM1: AnimType = 8;
pub const AnimType_ANIM_NAPALM2: AnimType = 9;
pub const AnimType_ANIM_NAPALM3: AnimType = 10;
pub const AnimType_ANIM_SMOKE_PUFF: AnimType = 11;
pub const AnimType_ANIM_PIFF: AnimType = 12;
pub const AnimType_ANIM_PIFFPIFF: AnimType = 13;
pub const AnimType_ANIM_FLAME_N: AnimType = 14;
pub const AnimType_ANIM_FLAME_NE: AnimType = 15;
pub const AnimType_ANIM_FLAME_E: AnimType = 16;
pub const AnimType_ANIM_FLAME_SE: AnimType = 17;
pub const AnimType_ANIM_FLAME_S: AnimType = 18;
pub const AnimType_ANIM_FLAME_SW: AnimType = 19;
pub const AnimType_ANIM_FLAME_W: AnimType = 20;
pub const AnimType_ANIM_FLAME_NW: AnimType = 21;
pub const AnimType_ANIM_CHEM_N: AnimType = 22;
pub const AnimType_ANIM_CHEM_NE: AnimType = 23;
pub const AnimType_ANIM_CHEM_E: AnimType = 24;
pub const AnimType_ANIM_CHEM_SE: AnimType = 25;
pub const AnimType_ANIM_CHEM_S: AnimType = 26;
pub const AnimType_ANIM_CHEM_SW: AnimType = 27;
pub const AnimType_ANIM_CHEM_W: AnimType = 28;
pub const AnimType_ANIM_CHEM_NW: AnimType = 29;
pub const AnimType_ANIM_FIRE_SMALL: AnimType = 30;
pub const AnimType_ANIM_FIRE_MED: AnimType = 31;
pub const AnimType_ANIM_FIRE_MED2: AnimType = 32;
pub const AnimType_ANIM_FIRE_TINY: AnimType = 33;
pub const AnimType_ANIM_MUZZLE_FLASH: AnimType = 34;
pub const AnimType_ANIM_SMOKE_M: AnimType = 35;
pub const AnimType_ANIM_BURN_SMALL: AnimType = 36;
pub const AnimType_ANIM_BURN_MED: AnimType = 37;
pub const AnimType_ANIM_BURN_BIG: AnimType = 38;
pub const AnimType_ANIM_ON_FIRE_SMALL: AnimType = 39;
pub const AnimType_ANIM_ON_FIRE_MED: AnimType = 40;
pub const AnimType_ANIM_ON_FIRE_BIG: AnimType = 41;
pub const AnimType_ANIM_SAM_N: AnimType = 42;
pub const AnimType_ANIM_SAM_NE: AnimType = 43;
pub const AnimType_ANIM_SAM_E: AnimType = 44;
pub const AnimType_ANIM_SAM_SE: AnimType = 45;
pub const AnimType_ANIM_SAM_S: AnimType = 46;
pub const AnimType_ANIM_SAM_SW: AnimType = 47;
pub const AnimType_ANIM_SAM_W: AnimType = 48;
pub const AnimType_ANIM_SAM_NW: AnimType = 49;
pub const AnimType_ANIM_GUN_N: AnimType = 50;
pub const AnimType_ANIM_GUN_NE: AnimType = 51;
pub const AnimType_ANIM_GUN_E: AnimType = 52;
pub const AnimType_ANIM_GUN_SE: AnimType = 53;
pub const AnimType_ANIM_GUN_S: AnimType = 54;
pub const AnimType_ANIM_GUN_SW: AnimType = 55;
pub const AnimType_ANIM_GUN_W: AnimType = 56;
pub const AnimType_ANIM_GUN_NW: AnimType = 57;
pub const AnimType_ANIM_LZ_SMOKE: AnimType = 58;
pub const AnimType_ANIM_ION_CANNON: AnimType = 59;
pub const AnimType_ANIM_ATOM_BLAST: AnimType = 60;
pub const AnimType_ANIM_CRATE_DEVIATOR: AnimType = 61;
pub const AnimType_ANIM_CRATE_DOLLAR: AnimType = 62;
pub const AnimType_ANIM_CRATE_EARTH: AnimType = 63;
pub const AnimType_ANIM_CRATE_EMPULSE: AnimType = 64;
pub const AnimType_ANIM_CRATE_INVUN: AnimType = 65;
pub const AnimType_ANIM_CRATE_MINE: AnimType = 66;
pub const AnimType_ANIM_CRATE_RAPID: AnimType = 67;
pub const AnimType_ANIM_CRATE_STEALTH: AnimType = 68;
pub const AnimType_ANIM_CRATE_MISSILE: AnimType = 69;
pub const AnimType_ANIM_ATOM_DOOR: AnimType = 70;
pub const AnimType_ANIM_MOVE_FLASH: AnimType = 71;
pub const AnimType_ANIM_OILFIELD_BURN: AnimType = 72;
pub const AnimType_ANIM_TRIC_DIE: AnimType = 73;
pub const AnimType_ANIM_TREX_DIE: AnimType = 74;
pub const AnimType_ANIM_STEG_DIE: AnimType = 75;
pub const AnimType_ANIM_RAPT_DIE: AnimType = 76;
pub const AnimType_ANIM_CHEM_BALL: AnimType = 77;
pub const AnimType_ANIM_FLAG: AnimType = 78;
pub const AnimType_ANIM_BEACON: AnimType = 79;
pub const AnimType_ANIM_FIRE_SMALL_VIRTUAL: AnimType = 80;
pub const AnimType_ANIM_FIRE_MED_VIRTUAL: AnimType = 81;
pub const AnimType_ANIM_FIRE_MED2_VIRTUAL: AnimType = 82;
pub const AnimType_ANIM_FIRE_TINY_VIRTUAL: AnimType = 83;
pub const AnimType_ANIM_BEACON_VIRTUAL: AnimType = 84;
pub const AnimType_ANIM_COUNT: AnimType = 85;
pub const AnimType_ANIM_FIRST: AnimType = 0;
pub type LayerType = libc::c_char;
pub const LayerType_LAYER_NONE: LayerType = -1;
pub const LayerType_LAYER_GROUND: LayerType = 0;
pub const LayerType_LAYER_AIR: LayerType = 1;
pub const LayerType_LAYER_TOP: LayerType = 2;
pub const LayerType_LAYER_COUNT: LayerType = 3;
pub const LayerType_LAYER_FIRST: LayerType = 0;
pub type LandType = u8;
pub const LandType_LAND_CLEAR: LandType = 0;
pub const LandType_LAND_ROAD: LandType = 1;
pub const LandType_LAND_WATER: LandType = 2;
pub const LandType_LAND_ROCK: LandType = 3;
pub const LandType_LAND_WALL: LandType = 4;
pub const LandType_LAND_TIBERIUM: LandType = 5;
pub const LandType_LAND_BEACH: LandType = 6;
pub const LandType_LAND_COUNT: LandType = 7;
pub type MarkType = u8;
pub const MarkType_MARK_UP: MarkType = 0;
pub const MarkType_MARK_DOWN: MarkType = 1;
pub const MarkType_MARK_CHANGE: MarkType = 2;
pub const MarkType_MARK_OVERLAP_DOWN: MarkType = 3;
pub const MarkType_MARK_OVERLAP_UP: MarkType = 4;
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
pub const SpeedType_SPEED_HARVESTER: SpeedType = 2;
pub const SpeedType_SPEED_WHEEL: SpeedType = 3;
pub const SpeedType_SPEED_WINGED: SpeedType = 4;
pub const SpeedType_SPEED_HOVER: SpeedType = 5;
pub const SpeedType_SPEED_FLOAT: SpeedType = 6;
pub const SpeedType_SPEED_COUNT: SpeedType = 7;
pub const SpeedType_SPEED_FIRST: SpeedType = 0;
pub type PCPType = u8;
pub const PCPType_PCP_START: PCPType = 0;
pub const PCPType_PCP_END: PCPType = 1;
pub const PCPType_PCP_MOVE: PCPType = 2;
pub const PCPType_PCP_SCATTER: PCPType = 3;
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
pub type GameEnum = u8;
pub const GameEnum_GAME_NORMAL: GameEnum = 0;
pub const GameEnum_GAME_MODEM: GameEnum = 1;
pub const GameEnum_GAME_NULL_MODEM: GameEnum = 2;
pub const GameEnum_GAME_IPX: GameEnum = 3;
pub const GameEnum_GAME_INTERNET: GameEnum = 4;
pub const GameEnum_GAME_GLYPHX_MULTIPLAYER: GameEnum = 5;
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
pub type KindType = u8;
pub const KindType_KIND_NONE: KindType = 0;
pub const KindType_KIND_CELL: KindType = 1;
pub const KindType_KIND_UNIT: KindType = 2;
pub const KindType_KIND_INFANTRY: KindType = 3;
pub const KindType_KIND_BUILDING: KindType = 4;
pub const KindType_KIND_TERRAIN: KindType = 5;
pub const KindType_KIND_AIRCRAFT: KindType = 6;
pub const KindType_KIND_TEMPLATE: KindType = 7;
pub const KindType_KIND_BULLET: KindType = 8;
pub const KindType_KIND_ANIMATION: KindType = 9;
pub const KindType_KIND_TRIGGER: KindType = 10;
pub const KindType_KIND_TEAM: KindType = 11;
pub const KindType_KIND_TEAMTYPE: KindType = 12;
pub unsafe fn Build_Target_5(mut kind: KindType, mut value: i32) -> i32 {
    return ((((kind as u32) << (12)) | (value as u32)) as i32);
}
pub unsafe fn Target_Kind_6(mut a: i32) -> KindType {
    return (((a as u32) >> (12)) as KindType);
}
pub unsafe fn Target_Value_7(mut a: i32) -> u32 {
    return ((a as u32) & ((((1_u32) << (12)) as u32).wrapping_sub((1_u32 as u32))));
}
pub unsafe fn Is_Target_Cell_8(mut a: i32) -> bool {
    return (((unsafe { Target_Kind_6(a) }) as i32) == (KindType_KIND_CELL as i32));
}
pub unsafe fn Is_Target_Infantry_9(mut a: i32) -> bool {
    return (((unsafe { Target_Kind_6(a) }) as i32) == (KindType_KIND_INFANTRY as i32));
}
pub unsafe fn Is_Target_Bullet_10(mut a: i32) -> bool {
    return (((unsafe { Target_Kind_6(a) }) as i32) == (KindType_KIND_BULLET as i32));
}
pub unsafe fn Is_Target_Terrain_11(mut a: i32) -> bool {
    return (((unsafe { Target_Kind_6(a) }) as i32) == (KindType_KIND_TERRAIN as i32));
}
pub unsafe fn Is_Target_Unit_12(mut a: i32) -> bool {
    return (((unsafe { Target_Kind_6(a) }) as i32) == (KindType_KIND_UNIT as i32));
}
pub unsafe fn Is_Target_Building_13(mut a: i32) -> bool {
    return (((unsafe { Target_Kind_6(a) }) as i32) == (KindType_KIND_BUILDING as i32));
}
pub unsafe fn Is_Target_Template_14(mut a: i32) -> bool {
    return (((unsafe { Target_Kind_6(a) }) as i32) == (KindType_KIND_TEMPLATE as i32));
}
pub unsafe fn Is_Target_Aircraft_15(mut a: i32) -> bool {
    return (((unsafe { Target_Kind_6(a) }) as i32) == (KindType_KIND_AIRCRAFT as i32));
}
pub unsafe fn Is_Target_Animation_16(mut a: i32) -> bool {
    return (((unsafe { Target_Kind_6(a) }) as i32) == (KindType_KIND_ANIMATION as i32));
}
pub unsafe fn Is_Target_Team_17(mut a: i32) -> bool {
    return (((unsafe { Target_Kind_6(a) }) as i32) == (KindType_KIND_TEAM as i32));
}
pub unsafe fn Is_Target_TeamType_18(mut a: i32) -> bool {
    return (((unsafe { Target_Kind_6(a) }) as i32) == (KindType_KIND_TEAMTYPE as i32));
}
pub unsafe fn Is_Target_Trigger_19(mut a: i32) -> bool {
    return (((unsafe { Target_Kind_6(a) }) as i32) == (KindType_KIND_TRIGGER as i32));
}
pub type anon_20 = u32;
pub const anon_20_DIR_MIN: anon_20 = 0;
pub const anon_20_DIR_N: anon_20 = 0;
pub const anon_20_DIR_NE: anon_20 = 32;
pub const anon_20_DIR_E: anon_20 = 64;
pub const anon_20_DIR_SE: anon_20 = 96;
pub const anon_20_DIR_S: anon_20 = 128;
pub const anon_20_DIR_SW: anon_20 = 160;
pub const anon_20_DIR_W: anon_20 = 192;
pub const anon_20_DIR_NW: anon_20 = 224;
pub const anon_20_DIR_MAX: anon_20 = 255;
pub unsafe fn min_21(mut value1: i32, mut value2: i32) -> i32 {
    if ((value1) < (value2)) {
        return (value1);
    }
    return (value2);
}
pub unsafe fn max_22(mut value1: i32, mut value2: i32) -> i32 {
    if ((value1) > (value2)) {
        return (value1);
    }
    return (value2);
}
pub unsafe fn stricmp_23(mut a: *const libc::c_char, mut b: *const libc::c_char) -> i32 {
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
static mut PRECISION_24: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { (((1) << (16)) as u32) });
pub unsafe fn operator_mul_25(mut lvalue: i32, rvalue: *const fixed) -> i32 {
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
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_24)) as u64),
            ))
            .wrapping_div(((denominator as u32) as u64))) as u32);
        }
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (((((*this).Raw as u64).wrapping_add(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_24)) >> (1)) as u64),
        ))
        .wrapping_div(((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_24)) as u64)))
            as u32);
    }
    pub unsafe fn operator_mul_assign(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        (*this).Raw = (((((*this).Raw as u64).wrapping_mul(((*rvalue).Raw as u64)))
            .wrapping_div(((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_24)) as u64)))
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
pub unsafe fn Coord_X_26(mut coord: u32) -> u16 {
    return (((coord) & (65535_u32)) as u16);
}
pub unsafe fn Coord_Y_27(mut coord: u32) -> u16 {
    return (((coord) >> (16)) as u16);
}
pub unsafe fn Cell_X_28(mut cell: i16) -> i32 {
    return ((((cell as u16) as u32) & (127_u32)) as i32);
}
pub unsafe fn Cell_Y_29(mut cell: i16) -> i32 {
    return (((((cell as u16) as u32) >> (7)) & (127_u32)) as i32);
}
pub unsafe fn XY_Coord_30(mut x: u16, mut y: u16) -> u32 {
    return ((x as u32) | ((y as u32) << (16)));
}
pub unsafe fn XY_Cell_31(mut x: i32, mut y: i32) -> i16 {
    return ((((x as u32) & (127_u32)) | (((y as u32) & (127_u32)) << (7))) as i16);
}
pub unsafe fn Cell_Coord_32(mut cell: i16) -> u32 {
    let mut cx: u32 = ((unsafe { Cell_X_28(cell) }) as u32);
    let mut cy: u32 = ((unsafe { Cell_Y_29(cell) }) as u32);
    return ((((cx) << (8)) | (((256) / (2)) as u32))
        | ((((cy) << (8)) | (((256) / (2)) as u32)) << (16)));
}
pub unsafe fn Lepton_To_Pixel_33(mut lepton: i32) -> i32 {
    return (((((lepton) * (24)) + ((256) / (2)))
        - (if ((lepton) < (0)) { ((256) - (1)) } else { 0 }))
        / (256));
}
pub unsafe fn Pixel_To_Lepton_34(mut pixel: i32) -> i32 {
    return (((((pixel) * (256)) + ((24) / (2)))
        - (if ((pixel) < (0)) { ((24) - (1)) } else { 0 }))
        / (24));
}
pub unsafe fn Coord_Snap_35(mut coord: u32) -> u32 {
    return (((coord) & (4278255360_u32))
        | ((((256) / (2)) as u32) | ((((256) / (2)) as u32) << (16))));
}
pub unsafe fn Coord_Fraction_36(mut coord: u32) -> u32 {
    return ((coord) & (16711935_u32));
}
pub unsafe fn Coord_Add_37(mut coord1: u32, mut coord2: u32) -> u32 {
    let mut x: u32 = ((((((unsafe { Coord_X_26(coord1) }) as i16) as i32)
        + (((unsafe { Coord_X_26(coord2) }) as i16) as i32)) as u16) as u32);
    let mut y: u32 = ((((((unsafe { Coord_Y_27(coord1) }) as i16) as i32)
        + (((unsafe { Coord_Y_27(coord2) }) as i16) as i32)) as u16) as u32);
    return (((x) | ((y) << (16))) as u32);
}
pub unsafe fn Coord_Sub_38(mut coord1: u32, mut coord2: u32) -> u32 {
    let mut x: u32 = ((((((unsafe { Coord_X_26(coord1) }) as i16) as i32)
        - (((unsafe { Coord_X_26(coord2) }) as i16) as i32)) as u16) as u32);
    let mut y: u32 = ((((((unsafe { Coord_Y_27(coord1) }) as i16) as i32)
        - (((unsafe { Coord_Y_27(coord2) }) as i16) as i32)) as u16) as u32);
    return (((x) | ((y) << (16))) as u32);
}
pub static mut AdjacentCell_39: std::cell::LazyCell<[i16; 8]> =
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
pub static mut AdjacentCoord_40: std::cell::LazyCell<[u32; 8]> =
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
pub static mut Facing32Table_41: std::cell::LazyCell<[u8; 256]> =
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
pub unsafe fn Dir_To_32_42(mut facing: u8) -> i32 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Facing32Table_41))[(facing) as usize]
        as i32);
}
pub unsafe fn Facing_To_32_43(mut facing: u8) -> i32 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Facing32Table_41))[(facing) as usize]
        as i32);
}
pub unsafe fn Dir_Facing_44(mut dir: u8) -> i32 {
    return (((dir as i32) >> (5)) & (7));
}
pub unsafe fn Desired_Facing8_45(mut x1: i32, mut y1: i32, mut x2: i32, mut y2: i32) -> u8 {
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
pub unsafe fn Desired_Facing256_46(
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
pub unsafe fn Direction256_47(mut coord1: u32, mut coord2: u32) -> u8 {
    return (unsafe {
        let _srcx: i32 = ((unsafe { Coord_X_26(coord1) }) as i32);
        let _srcy: i32 = ((unsafe { Coord_Y_27(coord1) }) as i32);
        let _dstx: i32 = ((unsafe { Coord_X_26(coord2) }) as i32);
        let _dsty: i32 = ((unsafe { Coord_Y_27(coord2) }) as i32);
        Desired_Facing256_46(_srcx, _srcy, _dstx, _dsty)
    });
}
pub unsafe fn Direction_48(mut coord1: u32, mut coord2: u32) -> u8 {
    return (unsafe {
        let _srcx: i32 = ((unsafe { Coord_X_26(coord1) }) as i32);
        let _srcy: i32 = ((unsafe { Coord_Y_27(coord1) }) as i32);
        let _dstx: i32 = ((unsafe { Coord_X_26(coord2) }) as i32);
        let _dsty: i32 = ((unsafe { Coord_Y_27(coord2) }) as i32);
        Desired_Facing256_46(_srcx, _srcy, _dstx, _dsty)
    });
}
pub unsafe fn Direction_49(mut cell1: i16, mut cell2: i16) -> u8 {
    return (unsafe {
        let _x1: i32 = (unsafe { Cell_X_28(cell1) });
        let _y1: i32 = (unsafe { Cell_Y_29(cell1) });
        let _x2: i32 = (unsafe { Cell_X_28(cell2) });
        let _y2: i32 = (unsafe { Cell_Y_29(cell2) });
        Desired_Facing8_45(_x1, _y1, _x2, _y2)
    });
}
pub unsafe fn Adjacent_Cell_50(mut coord: u32, mut dir: FacingType) -> u32 {
    return (unsafe {
        Coord_Snap_35(
            (unsafe {
                Coord_Add_37(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut AdjacentCoord_40))
                        [((dir as i32) & (7)) as usize],
                    coord,
                )
            }),
        )
    });
}
pub unsafe fn Adjacent_Cell_51(mut coord: u32, mut dir: u8) -> u32 {
    return (unsafe { Adjacent_Cell_50(coord, ((unsafe { Dir_Facing_44(dir) }) as FacingType)) });
}
pub unsafe fn Adjacent_Cell_52(mut cell: i16, mut dir: FacingType) -> i16 {
    return (((cell as i32)
        + ((*std::cell::LazyCell::force_mut(&mut *&raw mut AdjacentCell_39))[(dir) as usize]
            as i32)) as i16);
}
pub unsafe fn Coord_Cell_53(mut coord: u32) -> i16 {
    let mut cx: u32 = (((coord) >> (8)) & (255_u32));
    let mut cy: u32 = (((coord) >> (24)) & (255_u32));
    return ((((cx) & (127_u32)) | (((cy) & (127_u32)) << (7))) as i16);
}
pub unsafe fn Distance_54(mut coord1: u32, mut coord2: u32) -> i32 {
    let mut diff1: i32 = 0_i32;
    let mut diff2: i32 = 0_i32;
    diff1 = (((unsafe { Coord_Y_27(coord1) }) as i32) - ((unsafe { Coord_Y_27(coord2) }) as i32));
    if ((diff1) < (0)) {
        diff1 = -diff1;
    }
    diff2 = (((unsafe { Coord_X_26(coord1) }) as i32) - ((unsafe { Coord_X_26(coord2) }) as i32));
    if ((diff2) < (0)) {
        diff2 = -diff2;
    }
    if ((diff1) > (diff2)) {
        return (((diff1 as u32).wrapping_add(((diff2 as u32).wrapping_div(2_u32)))) as i32);
    }
    return (((diff2 as u32).wrapping_add(((diff1 as u32).wrapping_div(2_u32)))) as i32);
}
pub unsafe fn Random_Pick_56(mut low: i32, mut high: i32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RandomPickCalls_55)).postfix_inc();
    return (low);
}
pub unsafe fn calcx_57(mut param1: i16, mut distance: i16) -> i32 {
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
pub unsafe fn calcy_58(mut param1: i16, mut distance: i16) -> i32 {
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
pub unsafe fn Move_Point_59(x: *mut i16, y: *mut i16, mut dir: u8, mut distance: u16) {
    distance = distance;
    {
        let __tmp_1 = (unsafe {
            calcx_57(
                ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _cos_table_62))
                    .offset((dir) as isize)) as i16),
                (distance as i16),
            )
        });
        (*x) = (((*x) as i32) + __tmp_1) as i16
    };
    {
        let __tmp_2 = (unsafe {
            calcy_58(
                ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _sin_table_63))
                    .offset((dir) as isize)) as i16),
                (distance as i16),
            )
        });
        (*y) = (((*y) as i32) + __tmp_2) as i16
    };
}
static mut CosTable_60: std::cell::LazyCell<[u8; 256]> = std::cell::LazyCell::new(|| unsafe {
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
static mut SinTable_61: std::cell::LazyCell<[u8; 256]> = std::cell::LazyCell::new(|| unsafe {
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
static mut _cos_table_62: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe {
        ((&(*std::cell::LazyCell::force_mut(&mut *&raw mut CosTable_60))[(0) as usize] as *const u8)
            as *const u8 as *mut libc::c_char)
            .cast_const()
    });
static mut _sin_table_63: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe {
        ((&(*std::cell::LazyCell::force_mut(&mut *&raw mut SinTable_61))[(0) as usize] as *const u8)
            as *const u8 as *mut libc::c_char)
            .cast_const()
    });
pub unsafe fn Coord_Move_64(mut start: u32, mut dir: u8, mut distance: u16) -> u32 {
    (unsafe {
        let _x: *mut i16 = &mut (*((&mut start as *mut u32) as *mut i16));
        let _y: *mut i16 = &mut (*(((&mut start as *mut u32) as *mut i16).offset((1) as isize)));
        Move_Point_59(_x, _y, dir, distance)
    });
    return (start);
}
pub unsafe fn Coord_Scatter_65(mut coord: u32, mut distance: u32, mut lock: bool) -> u32 {
    let mut newcoord: u32 = 0_u32;
    newcoord = (unsafe {
        Coord_Move_64(
            coord,
            ((unsafe { Random_Pick_56((anon_20_DIR_N as i32), (anon_20_DIR_MAX as i32)) }) as u8),
            (distance as u16),
        )
    });
    if (((newcoord) & (2147516416_u32)) != 0) {
        newcoord = coord;
    }
    if lock {
        newcoord = (unsafe { Coord_Snap_35(newcoord) });
    }
    return (newcoord);
}
pub unsafe fn Coord_XLepton_66(mut coord: u32) -> u16 {
    return (((coord) & (255_u32)) as u16);
}
pub unsafe fn Coord_YLepton_67(mut coord: u32) -> u16 {
    return ((((coord) >> (16)) & (255_u32)) as u16);
}
pub static mut Pixel2Lepton_68: std::cell::LazyCell<[u8; 24]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            0_u8, 11_u8, 21_u8, 32_u8, 43_u8, 53_u8, 64_u8, 75_u8, 85_u8, 96_u8, 107_u8, 117_u8,
            128_u8, 139_u8, 149_u8, 160_u8, 171_u8, 181_u8, 192_u8, 203_u8, 213_u8, 224_u8, 235_u8,
            245_u8,
        ]
    });
pub unsafe fn Coord_Spillage_List_69(mut coord: u32, mut maxsize: i32) -> *const i16 {
    let mut index: i32 = 0;
    let mut x: i32 = 0_i32;
    let mut y: i32 = 0_i32;
    if ((maxsize) > ((24) * (2))) {
        return (&(*std::cell::LazyCell::force_mut(&mut *&raw mut _gigundo_73))[(0) as usize]
            as *const i16);
    }
    if ((maxsize) > (24)) {
        maxsize = ((unsafe { min_21(maxsize, ((24) * (2))) }) / (2));
        x = (((24) * ((unsafe { Coord_XLepton_66(coord) }) as i32)) / (256));
        y = (((24) * ((unsafe { Coord_YLepton_67(coord) }) as i32)) / (256));
        let mut left: i32 = ((x) - (maxsize));
        let mut right: i32 = ((x) + (maxsize));
        let mut top: i32 = ((y) - (maxsize));
        let mut bottom: i32 = ((y) + (maxsize));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_71))
            [(index.postfix_inc()) as usize] = 0_i16;
        if ((left) < (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_71))
                [(index.postfix_inc()) as usize] = (-1_i32 as i16);
        }
        if ((right) >= (24)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_71))
                [(index.postfix_inc()) as usize] = 1_i16;
        }
        if ((top) < (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_71))
                [(index.postfix_inc()) as usize] = (-128_i32 as i16);
        }
        if ((bottom) >= (24)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_71))
                [(index.postfix_inc()) as usize] = 128_i16;
        }
        if ((left) < (0)) && ((top) < (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_71))
                [(index.postfix_inc()) as usize] = (-((128) + (1)) as i16);
        }
        if ((right) >= (24)) && ((bottom) >= (24)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_71))
                [(index.postfix_inc()) as usize] = (((128) + (1)) as i16);
        }
        if ((left) < (0)) && ((bottom) >= (24)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_71))
                [(index.postfix_inc()) as usize] = (((128) - (1)) as i16);
        }
        if ((right) >= (24)) && ((top) < (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_71))
                [(index.postfix_inc()) as usize] = (-((128) - (1)) as i16);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_71))[(index) as usize] = 32767_i16;
        return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_71))[(0) as usize]
            as *mut i16)
            .cast_const();
    }
    let mut posval: i32 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Pixel2Lepton_68))
        [(((24) - (maxsize)) / (2)) as usize] as i32);
    x = (((unsafe { Coord_XLepton_66(coord) }) as i32) - (128));
    y = (((unsafe { Coord_YLepton_67(coord) }) as i32) - (128));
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
    return (&(*std::cell::LazyCell::force_mut(&mut *&raw mut _MoveSpillage_70))
        [((*std::cell::LazyCell::force_mut(&mut *&raw mut _SpillTable_72))[(index) as usize])
            as usize][(0) as usize] as *const i16);
}
static mut _MoveSpillage_70: std::cell::LazyCell<[[i16; 5]; 9]> =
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
static mut _manual_71: std::cell::LazyCell<[i16; 10]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16; 10] });
static mut _SpillTable_72: std::cell::LazyCell<[i8; 16]> = std::cell::LazyCell::new(|| unsafe {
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
static mut _gigundo_73: std::cell::LazyCell<[i16; 26]> = std::cell::LazyCell::new(|| unsafe {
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
pub unsafe fn Distance_80(mut target1: i32, mut target2: i32) -> i32 {
    return (unsafe {
        let _coord1: u32 = (unsafe { As_Coord_81(target1) });
        let _coord2: u32 = (unsafe { As_Coord_81(target2) });
        Distance_54(_coord1, _coord2)
    });
}
pub unsafe fn As_Target_82(mut cell: i16) -> i32 {
    return ((((KindType_KIND_CELL as u32) << (12)) | (cell as u32)) as i32);
}
pub type ArmorType = u8;
pub const ArmorType_ARMOR_NONE: ArmorType = 0;
pub const ArmorType_ARMOR_WOOD: ArmorType = 1;
pub const ArmorType_ARMOR_ALUMINUM: ArmorType = 2;
pub const ArmorType_ARMOR_STEEL: ArmorType = 3;
pub const ArmorType_ARMOR_CONCRETE: ArmorType = 4;
pub const ArmorType_ARMOR_COUNT: ArmorType = 5;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_assign, move_assign)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct AbstractTypeClass {
    pub IniName: [libc::c_char; 9],
    pub Name: i32,
}
impl AbstractTypeClass {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).IniName).write([0; 9]);
        (&raw mut (*this).Name).write(0);
        (*this).IniName[(0) as usize] = ('\0' as libc::c_char);
    }
}
impl DefaultConstructibleUnsafe for AbstractTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IniName).write([0; 9]);
        (&raw mut (*this).Name).write(0);
        (*this).IniName[(0) as usize] = ('\0' as libc::c_char);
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
    pub IsCrushable: u32,
    pub IsStealthy: u32,
    pub IsSelectable: u32,
    pub IsLegalTarget: u32,
    pub IsInsignificant: u32,
    pub IsImmune: u32,
    pub IsFlammable: u32,
    pub IsSentient: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const ::libc::c_void,
    pub RadarIcon: *const ::libc::c_void,
}
impl ObjectTypeClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).IsCrushable).write(0_u32);
        (&raw mut (*this).IsStealthy).write(0_u32);
        (&raw mut (*this).IsSelectable).write(0_u32);
        (&raw mut (*this).IsLegalTarget).write(0_u32);
        (&raw mut (*this).IsInsignificant).write(0_u32);
        (&raw mut (*this).IsImmune).write(0_u32);
        (&raw mut (*this).IsFlammable).write(0_u32);
        (&raw mut (*this).IsSentient).write(0_u32);
        (&raw mut (*this).Armor).write(ArmorType_ARMOR_NONE);
        (&raw mut (*this).MaxStrength).write(0_u16);
        (&raw mut (*this).ImageData).write(std::ptr::null());
        (&raw mut (*this).RadarIcon).write(std::ptr::null());
    }
    pub unsafe fn Get_Image_Data(this: *const Self) -> *const ::libc::c_void {
        return ((*this).ImageData);
    }
    pub unsafe fn Get_Radar_Data(this: *const Self) -> *const ::libc::c_void {
        return ((*this).RadarIcon);
    }
}
impl DefaultConstructibleUnsafe for ObjectTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsCrushable).write(0_u32);
        (&raw mut (*this).IsStealthy).write(0_u32);
        (&raw mut (*this).IsSelectable).write(0_u32);
        (&raw mut (*this).IsLegalTarget).write(0_u32);
        (&raw mut (*this).IsInsignificant).write(0_u32);
        (&raw mut (*this).IsImmune).write(0_u32);
        (&raw mut (*this).IsFlammable).write(0_u32);
        (&raw mut (*this).IsSentient).write(0_u32);
        (&raw mut (*this).Armor).write(ArmorType_ARMOR_NONE);
        (&raw mut (*this).MaxStrength).write(0_u16);
        (&raw mut (*this).ImageData).write(std::ptr::null());
        (&raw mut (*this).RadarIcon).write(std::ptr::null());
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
    pub IsArcing: u32,
    pub IsHoming: u32,
    pub IsDropping: u32,
    pub IsInvisible: u32,
    pub IsProximityArmed: u32,
    pub IsFlameEquipped: u32,
    pub IsFueled: u32,
    pub IsFaceless: u32,
    pub IsInaccurate: u32,
    pub IsTranslucent: u32,
    pub IsAntiAircraft: u32,
    pub Type: BulletType,
    pub MaxSpeed: MPHType,
    pub Warhead: WarheadType,
    pub Explosion: AnimType,
    pub ROT: u8,
    pub Arming: i32,
    pub Range: i32,
}
impl BulletTypeClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).IsHigh).write(0_u32);
        (&raw mut (*this).IsArcing).write(0_u32);
        (&raw mut (*this).IsHoming).write(0_u32);
        (&raw mut (*this).IsDropping).write(0_u32);
        (&raw mut (*this).IsInvisible).write(0_u32);
        (&raw mut (*this).IsProximityArmed).write(0_u32);
        (&raw mut (*this).IsFlameEquipped).write(0_u32);
        (&raw mut (*this).IsFueled).write(0_u32);
        (&raw mut (*this).IsFaceless).write(0_u32);
        (&raw mut (*this).IsInaccurate).write(0_u32);
        (&raw mut (*this).IsTranslucent).write(0_u32);
        (&raw mut (*this).IsAntiAircraft).write(0_u32);
        (&raw mut (*this).Type).write(BulletType_BULLET_NONE);
        (&raw mut (*this).MaxSpeed).write(MPHType_MPH_IMMOBILE);
        (&raw mut (*this).Warhead).write(WarheadType_WARHEAD_NONE);
        (&raw mut (*this).Explosion).write(AnimType_ANIM_NONE);
        (&raw mut (*this).ROT).write(0_u8);
        (&raw mut (*this).Arming).write(0);
        (&raw mut (*this).Range).write(0);
    }
}
impl DefaultConstructibleUnsafe for BulletTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsHigh).write(0_u32);
        (&raw mut (*this).IsArcing).write(0_u32);
        (&raw mut (*this).IsHoming).write(0_u32);
        (&raw mut (*this).IsDropping).write(0_u32);
        (&raw mut (*this).IsInvisible).write(0_u32);
        (&raw mut (*this).IsProximityArmed).write(0_u32);
        (&raw mut (*this).IsFlameEquipped).write(0_u32);
        (&raw mut (*this).IsFueled).write(0_u32);
        (&raw mut (*this).IsFaceless).write(0_u32);
        (&raw mut (*this).IsInaccurate).write(0_u32);
        (&raw mut (*this).IsTranslucent).write(0_u32);
        (&raw mut (*this).IsAntiAircraft).write(0_u32);
        (&raw mut (*this).Type).write(BulletType_BULLET_NONE);
        (&raw mut (*this).MaxSpeed).write(MPHType_MPH_IMMOBILE);
        (&raw mut (*this).Warhead).write(WarheadType_WARHEAD_NONE);
        (&raw mut (*this).Explosion).write(AnimType_ANIM_NONE);
        (&raw mut (*this).ROT).write(0_u8);
        (&raw mut (*this).Arming).write(0);
        (&raw mut (*this).Range).write(0);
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
        (&raw mut (*this).CurrentFacing).write((anon_20_DIR_N as u8));
        (&raw mut (*this).DesiredFacing).write((anon_20_DIR_N as u8));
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
            rate = (unsafe { min_21(rate, 127) });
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
            return (((unsafe { Dir_To_32_42((*this).CurrentFacing) })
                != (unsafe { Dir_To_32_42(oldfacing) })) as i32);
        }
        return ((false) as i32);
    }
}
impl DefaultConstructibleUnsafe for FacingClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).CurrentFacing).write((anon_20_DIR_N as u8));
        (&raw mut (*this).DesiredFacing).write((anon_20_DIR_N as u8));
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
}
impl CellClass {
    pub unsafe fn Land_Type(this: *const Self) -> LandType {
        return (if (((*this).OverrideLand as i32) != (LandType_LAND_COUNT as i32)) {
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
}
impl DefaultConstructibleUnsafe for CellClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Overlay).write(OverlayType_OVERLAY_NONE);
        (&raw mut (*this).OverlayData).write(0_u8);
        (&raw mut (*this).Land).write(LandType_LAND_CLEAR);
        (&raw mut (*this).OverrideLand).write(LandType_LAND_COUNT);
        (&raw mut (*this).IsVisible).write(false);
        (&raw mut (*this).BridgeHere).write(false);
        (&raw mut (*this).BuildingHere).write(false);
        (&raw mut (*this).TechnoFixture).write(std::ptr::null_mut());
        (&raw mut (*this).ThreatAdjustCalls).write(0);
        (&raw mut (*this).LastThreat).write(0);
        (&raw mut (*this).LastThreatHouse).write(HousesType_HOUSE_NONE);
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
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubMapCells_83))
            [((((unsafe { Coord_Cell_53(coord) }) as u16) as i32) & (16383)) as usize]);
    }
    pub unsafe fn operator_index_3(this: *const Self, mut coord: u32) -> *const CellClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut StubMapCells_83))
            [((((unsafe { Coord_Cell_53(coord) }) as u16) as i32) & (16383)) as usize]);
    }
    pub unsafe fn operator_index_4(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubMapCells_83))
            [(((cell as u16) as i32) & (16383)) as usize]);
    }
    pub unsafe fn operator_index_5(this: *const Self, mut cell: i16) -> *const CellClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut StubMapCells_83))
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
            Direction_48(
                (unsafe { AbstractClass::Center_Coord(this) }),
                (unsafe { AbstractClass::Target_Coord(&raw const (*object)) }),
            )
        });
    }
    pub unsafe fn Direction_11(this: *const Self, mut coord: u32) -> u8 {
        return (unsafe { Direction_48((unsafe { AbstractClass::Center_Coord(this) }), coord) });
    }
    pub unsafe fn Direction_12(this: *const Self, mut target: i32) -> u8 {
        return (unsafe {
            Direction_48(
                (unsafe { AbstractClass::Center_Coord(this) }),
                (unsafe { As_Coord_81(target) }),
            )
        });
    }
    pub unsafe fn Direction_13(this: *const Self, mut cell: i16) -> u8 {
        return (unsafe {
            Direction_49(
                (unsafe { Coord_Cell_53((unsafe { AbstractClass::Center_Coord(this) })) }),
                cell,
            )
        });
    }
    pub unsafe fn Distance_15(this: *const Self, mut coord: u32) -> i32 {
        return (unsafe { Distance_54((unsafe { AbstractClass::Center_Coord(this) }), coord) });
    }
    pub unsafe fn Distance_16(this: *const Self, mut object: *const AbstractClass) -> i32 {
        return (unsafe {
            Distance_54(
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
impl DefaultConstructibleUnsafe for AbstractClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).ID).write(0);
        (&raw mut (*this).Coord).write(0_u32);
        (&raw mut (*this).Height).write(0);
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).IsRecentlyCreated).write(0_u32);
    }
}
impl DestructibleUnsafe for AbstractClass {
    unsafe fn destroy(this: *mut Self) {}
}
pub type anon_90 = u32;
pub const anon_90_FLIGHT_LEVEL: anon_90 = 256;
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, CopyableUnsafe)]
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
    pub FallRiser: i32,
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
        (&raw mut (*this).FallRiser).write(0);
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
        (&raw mut (*this).FallRiser).write(0);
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
        return (((((*this).RTTI as i32) == (RTTIType_RTTI_INFANTRY as i32))
            || (((*this).RTTI as i32) == (RTTIType_RTTI_UNIT as i32)))
            || (((*this).RTTI as i32) == (RTTIType_RTTI_AIRCRAFT as i32)));
    }
    pub unsafe fn Is_Techno(this: *const Self) -> bool {
        return ((((((*this).RTTI as i32) == (RTTIType_RTTI_BUILDING as i32))
            || (((*this).RTTI as i32) == (RTTIType_RTTI_UNIT as i32)))
            || (((*this).RTTI as i32) == (RTTIType_RTTI_INFANTRY as i32)))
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
        return (LayerType_LAYER_GROUND);
    }
    pub unsafe fn Target_Coord(this: *const Self) -> u32 {
        return ((*this).Coord);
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
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_75))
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
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_88)),
                    _object,
                    _layer,
                )
            });
            if ((*(unsafe { ObjectClass::Class_Of((this).cast_const()) })).IsSentient != 0) {
                (unsafe {
                    LogicStub::Delete(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_89)),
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
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_75))
            && ((*this).IsInLimbo != 0))
            && (!((*this).IsDown != 0))
        {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_76)) != 0)
                || (((unsafe {
                    ObjectClass::Can_Enter_Cell(
                        (this).cast_const(),
                        (unsafe { Coord_Cell_53(coord) }),
                        FacingType_FACING_NONE,
                    )
                }) as i32)
                    == (MoveType_MOVE_OK as i32))
            {
                (*this).IsInLimbo = (false as u32);
                (*this).IsToDisplay = (false as u32);
                (*this).Coord = (unsafe {
                    (*(unsafe { ObjectClass::Class_Of((this).cast_const()) })).Coord_Fixup(coord)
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
                                        &mut *&raw mut Map_88,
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
                                        &mut *&raw mut Logic_89,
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
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_88)),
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
            (*this).Height += (*this).FallRiser;
            if (((*this).Height) <= (0)) {
                (*this).Height = 0;
                (*this).IsFalling = (false as u32);
                (unsafe { ObjectClass::Per_Cell_Process(this, PCPType_PCP_END) });
                (unsafe { Shorten_Attached_Anims_91(this) });
            }
            if ((*this).IsAnimAttached != 0) {
                (*this).FallRiser -= 1;
                (*this).FallRiser = (unsafe { max_22((*this).FallRiser, -3_i32) });
            } else {
                (*this).FallRiser -=
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_77)).Gravity;
                (*this).FallRiser = (unsafe { max_22((*this).FallRiser, -100_i32) });
            }
            if ((layer as i32)
                != ((unsafe { ObjectClass::In_Which_Layer((this).cast_const()) }) as i32))
            {
                (unsafe {
                    DisplayClass::Remove(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_88)),
                        (this).cast_const(),
                        layer,
                    )
                });
                (unsafe {
                    let _object: *const ObjectClass = (this).cast_const();
                    let _layer: LayerType =
                        (unsafe { ObjectClass::In_Which_Layer((this).cast_const()) });
                    DisplayClass::Submit(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_88)),
                        _object,
                        _layer,
                    )
                });
                if (((unsafe { ObjectClass::In_Which_Layer((this).cast_const()) }) as i32)
                    == (LayerType_LAYER_GROUND as i32))
                {
                    (unsafe {
                        let _cell: i16 = (unsafe {
                            Coord_Cell_53(
                                (unsafe { ObjectClass::Center_Coord((this).cast_const()) }),
                            )
                        });
                        let _object: *mut ObjectClass = this;
                        MapClass::Place_Down(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_88)),
                            _cell,
                            _object,
                        )
                    });
                } else {
                    (unsafe {
                        let _cell: i16 = (unsafe {
                            Coord_Cell_53(
                                (unsafe { ObjectClass::Center_Coord((this).cast_const()) }),
                            )
                        });
                        let _object: *mut ObjectClass = this;
                        MapClass::Pick_Up(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_88)),
                            _cell,
                            _object,
                        )
                    });
                }
            }
        }
    }
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsDown).write(0_u32);
        (&raw mut (*this).IsToDamage).write(0_u32);
        (&raw mut (*this).IsToDisplay).write(0_u32);
        (&raw mut (*this).IsInLimbo).write(1_u32);
        (&raw mut (*this).IsSelected).write(0_u32);
        (&raw mut (*this).IsSelectedMask).write(0_u32);
        (&raw mut (*this).IsAnimAttached).write(0_u32);
        (&raw mut (*this).IsFalling).write(0_u32);
        (&raw mut (*this).FallRiser).write(0);
        (&raw mut (*this).Strength).write(255_i16);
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
        (*this).Coord = 4294967295_u32;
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
    pub InRangeResult: bool,
    pub InRangeCalls: i32,
    pub WeaponRangeCalls: i32,
    pub WeaponRange0: i32,
    pub WeaponRange1: i32,
}
impl TechnoClass {
    pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).Type).write(std::ptr::null_mut());
        (&raw mut (*this).RiskValue).write(0);
        (&raw mut (*this).InRangeResult).write(false);
        (&raw mut (*this).InRangeCalls).write(0);
        (&raw mut (*this).WeaponRangeCalls).write(0);
        (&raw mut (*this).WeaponRange0).write(0);
        (&raw mut (*this).WeaponRange1).write(0);
    }
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).Type).write(std::ptr::null_mut());
        (&raw mut (*this).RiskValue).write(0);
        (&raw mut (*this).InRangeResult).write(false);
        (&raw mut (*this).InRangeCalls).write(0);
        (&raw mut (*this).WeaponRangeCalls).write(0);
        (&raw mut (*this).WeaponRange0).write(0);
        (&raw mut (*this).WeaponRange1).write(0);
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
    pub unsafe fn In_Range(this: *const Self, mut coord: u32, mut which: i32) -> bool {
        (*(this as *mut TechnoClass)).InRangeCalls.postfix_inc();
        return ((*this).InRangeResult);
    }
    pub unsafe fn Weapon_Range(this: *const Self, mut which: i32) -> i32 {
        (*(this as *mut TechnoClass)).WeaponRangeCalls.postfix_inc();
        return (if (which != 0) {
            (*this).WeaponRange1
        } else {
            (*this).WeaponRange0
        });
    }
}
impl DefaultConstructibleUnsafe for TechnoClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).Type).write(std::ptr::null_mut());
        (&raw mut (*this).RiskValue).write(0);
        (&raw mut (*this).InRangeResult).write(false);
        (&raw mut (*this).InRangeCalls).write(0);
        (&raw mut (*this).WeaponRangeCalls).write(0);
        (&raw mut (*this).WeaponRange0).write(0);
        (&raw mut (*this).WeaponRange1).write(0);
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
            if ((mark as i32) == (MarkType_MARK_CHANGE as i32)) {
                if ((*this).IsToDisplay != 0) {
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
                    (unsafe {
                        let _cell: i16 = (unsafe { Coord_Cell_53((*this).Coord) });
                        let _object: *mut ObjectClass = this;
                        MapClass::Overlap_Up(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_88)),
                            _cell,
                            _object,
                        )
                    });
                    (unsafe { ObjectClass::Mark_For_Redraw(this) });
                    return (true);
                }
                return (false);
            }
            if ((mark as i32) == (MarkType_MARK_OVERLAP_DOWN as i32)) {
                if (((*this).IsDown as i32) == (true as i32)) {
                    (unsafe {
                        let _cell: i16 = (unsafe { Coord_Cell_53((*this).Coord) });
                        let _object: *mut ObjectClass = this;
                        MapClass::Overlap_Down(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_88)),
                            _cell,
                            _object,
                        )
                    });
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
                cell = (unsafe { Coord_Cell_53((*this).Coord) });
            } else {
                tech = std::ptr::null_mut();
            }
            if ((mark as i32) == (MarkType_MARK_DOWN as i32)) && (!((*this).IsDown != 0)) {
                if ((!(tech).is_null())
                    && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_78)).Type as i32)
                        == (GameEnum_GAME_NORMAL as i32)))
                    && (((unsafe { ObjectClass::In_Which_Layer((this).cast_const()) }) as i32)
                        == (LayerType_LAYER_GROUND as i32))
                {
                    (unsafe {
                        CellClass::Adjust_Threat(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_4(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_88,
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
                    && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_78)).Type as i32)
                        == (GameEnum_GAME_NORMAL as i32)))
                    && (((unsafe { ObjectClass::In_Which_Layer((this).cast_const()) }) as i32)
                        == (LayerType_LAYER_GROUND as i32))
                {
                    (unsafe {
                        CellClass::Adjust_Threat(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_4(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_88,
                                    )),
                                    cell,
                                )
                            })),
                            house,
                            -threat,
                        )
                    });
                }
                (unsafe {
                    let _cell: i16 = (unsafe { Coord_Cell_53((*this).Coord) });
                    let _object: *mut ObjectClass = this;
                    MapClass::Overlap_Up(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_88)),
                        _cell,
                        _object,
                    )
                });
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
        let mut obj: *mut BuildingClass = (unsafe { As_Building_93(target, true) });
        let mut dist: i32 =
            (unsafe { AbstractClass::Distance_15(this, (unsafe { As_Coord_81(target) })) });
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
            operator_mul_25(_lvalue, &mut _rvalue)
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
                newcoord = (unsafe { Coord_Move_64((*coord), facing, (actual as u16)) });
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
        timeto = (unsafe { max_22(timeto, arming) });
        (*this).Timer = ((unsafe { min_21(timeto, 255) }) as u8);
        (*this).Arming = ((unsafe { min_21(arming, 255) }) as u8);
        (*this).HeadTo = target;
        (*this).Proximity = ((unsafe { Distance_54(location, target) }) as i16);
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
            proximity = (unsafe { Distance_54(newlocation, (*this).HeadTo) });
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
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_110)),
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
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, CopyableUnsafe)]
#[cpp_from(BulletType, construct_1, value)]
#[cpp_into(BulletType, to_BulletType)]
pub struct BulletClass {
    pub Class: *const BulletTypeClass,
    pub Payback: *mut TechnoClass,
    pub PrimaryFacing: FacingClass,
    pub IsInaccurate: u32,
    IsToAnimate: u32,
    Altitude: i32,
    Riser: i8,
    TarCom: i32,
    IsLocked: u32,
    SaveLoadPadding: [u8; 32],
}
impl BulletClass {
    pub unsafe fn to_BulletType(this: *const Self) -> BulletType {
        return (*(*this).Class).Type;
    }
    pub unsafe fn construct_1(this: *mut Self, mut id: BulletType) {
        (&raw mut (*this).Class).write((unsafe { BulletTypeClass::As_Reference(id) }));
        (&raw mut (*this).Payback).write(std::ptr::null_mut());
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).PrimaryFacing);
        (&raw mut (*this).IsInaccurate).write(0_u32);
        (&raw mut (*this).IsToAnimate).write(0_u32);
        (&raw mut (*this).Altitude).write(0_i32);
        (&raw mut (*this).Riser).write(0_i8);
        (&raw mut (*this).TarCom).write(0_i32);
        (&raw mut (*this).IsLocked).write(0_u32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);
        (*this).Altitude = 0;
        (*this).IsInaccurate = (false as u32);
        (*this).IsLocked = (true as u32);
        (*this).IsToAnimate = (false as u32);
        (*this).Payback = std::ptr::null_mut();
        (*this).Riser = 0_i8;
        (*this).Strength = ((*(*this).Class).MaxStrength as i16);
        (*this).TarCom = (0 as i32);
    }
}
impl DefaultConstructibleUnsafe for BulletClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).Payback).write(std::ptr::null_mut());
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).PrimaryFacing);
        (&raw mut (*this).IsInaccurate).write(0_u32);
        (&raw mut (*this).IsToAnimate).write(0_u32);
        (&raw mut (*this).Altitude).write(0_i32);
        (&raw mut (*this).Riser).write(0_i8);
        (&raw mut (*this).TarCom).write(0_i32);
        (&raw mut (*this).IsLocked).write(0_u32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);
        (*this).Payback = std::ptr::null_mut();
        (*this).IsToAnimate = (false as u32);
        (*this).Altitude = 0;
        (*this).Riser = 0_i8;
        (*this).TarCom = (0 as i32);
        (*this).Strength = 0_i16;
        (*this).IsLocked = (true as u32);
        (*this).IsInaccurate = (false as u32);
    }
}
impl DestructibleUnsafe for BulletClass {
    unsafe fn destroy(this: *mut Self) {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_75)) {
            (unsafe { ObjectClass::Limbo(this) });
        }
    }
}
static mut _list_119: std::cell::LazyCell<[i16; 10]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16; 10] });
static mut VTable_112: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
impl BulletClass {
    pub unsafe fn operator_new(mut _a0: usize) -> *mut ::libc::c_void {
        let mut ptr: *mut ::libc::c_void = (unsafe {
            BulletPoolClass::Allocate(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_111)),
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
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_111)),
                (ptr as *mut BulletClass),
            )
        });
    }
}
impl BulletClass {}
impl BulletClass {
    unsafe fn Occupy_List(&self) -> *const i16 {
        switch!(match ((unsafe {
            BulletClass::to_BulletType(&raw const (*(self as *const BulletClass)))
        }) as i32)
        {
            __v if __v == (BulletType_BULLET_FLAME as i32) => {
                return (unsafe { Coord_Spillage_List_69(self.Coord, 25) });
            }
            __v if __v == (BulletType_BULLET_NUKE_UP as i32)
                || __v == (BulletType_BULLET_NUKE_DOWN as i32) =>
            {
                return (unsafe { Coord_Spillage_List_69(self.Coord, 48) });
            }
            _ => {
                if (self.Altitude != 0) {
                    let ptr: *const i16 = (unsafe { Coord_Spillage_List_69(self.Coord, 5) });
                    let index: i32 = 0;
                    let cell1: i16 = (unsafe { Coord_Cell_53(self.Coord) });
                    'loop_: while (((*ptr.offset((index) as isize)) as i32) != (32767)) {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut _list_119))
                            [(index) as usize] = (*ptr.offset((index) as isize));
                        index.postfix_inc();
                    }
                    let coord: u32 = (unsafe { XY_Coord_30(0_u16, (self.Altitude as u16)) });
                    coord = (unsafe { Coord_Sub_38(self.Coord, coord) });
                    let cell2: i16 = (unsafe { Coord_Cell_53(coord) });
                    ptr = (unsafe { Coord_Spillage_List_69(coord, 5) });
                    'loop_: while (((*ptr) as i32) != (32767)) {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut _list_119))
                            [(index.postfix_inc()) as usize] = ((((*ptr.postfix_inc()) as i32)
                            + ((cell2 as i32) - (cell1 as i32)))
                            as i16);
                    }
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _list_119))[(index) as usize] =
                        32767_i16;
                    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut _list_119))
                        .as_mut_ptr())
                    .cast_const();
                }
            }
        });
        return (unsafe { Coord_Spillage_List_69(self.Coord, 10) });
    }
}
impl BulletClass {
    unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        if (unsafe { ObjectClass::Mark((self as *mut BulletClass), mark) }) {
            if !((*self.Class).IsInvisible != 0) {
                (unsafe {
                    let _cell: i16 = (unsafe { Coord_Cell_53(self.Coord) });
                    let _list: *const i16 = (unsafe { self.Occupy_List() });
                    DisplayClass::Refresh_Cells(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_88)),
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
        let coord: u32 = 0_u32;
        (unsafe { ObjectClass::AI((self as *mut BulletClass)) });
        let forced: bool = false;
        if ((*self.Class).IsArcing != 0) {
            self.Altitude += (self.Riser as i32);
            if ((self.Altitude) <= (0)) {
                forced = true;
            }
            if ((self.Riser as i32) > (-100_i32)) {
                self.Riser = ((self.Riser as i32) - 3) as i8;
            }
        }
        if ((*self.Class).IsDropping != 0) {
            self.Altitude += (self.Riser as i32);
            if ((self.Altitude) <= (0)) {
                forced = true;
            }
            if ((self.Riser as i32) > (-100_i32)) {
                self.Riser = ((self.Riser as i32) - 1) as i8;
            }
        }
        if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_74)) & (1)) != 0)
            && ((*self.Class).IsHoming != 0))
            && (unsafe { Target_Legal_117(self.TarCom) })
        {
            (unsafe {
                let _facing: u8 = (unsafe {
                    let _coord1: u32 = self.Coord;
                    let _coord2: u32 = (unsafe { As_Coord_81(self.TarCom) });
                    Direction256_47(_coord1, _coord2)
                });
                FacingClass::Set_Desired(&raw mut self.PrimaryFacing, _facing)
            });
        }
        coord = self.Coord;
        if ((*self.Class).IsFlameEquipped != 0) {
            if (self.IsToAnimate != 0) {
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
            self.IsToAnimate = (!(self.IsToAnimate != 0) as u32);
        }
        if ((unsafe { FacingClass::Is_Rotating(&raw const self.PrimaryFacing) }) != 0) {
            (unsafe {
                let _rate: i32 = ((*self.Class).ROT as i32);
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
                    (unsafe { AbstractClass::Delete_This((self as *mut BulletClass)) });
                    break 'switch;
                }
                _ => {
                    (unsafe { self.Mark(MarkType_MARK_CHANGE) });
                    if !((*self.Class).IsHigh != 0) {
                        let cellptr: *mut CellClass = (&mut (*(unsafe {
                            MapClass::operator_index_4(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_88)),
                                (unsafe { Coord_Cell_53(coord) }),
                            )
                        }))
                            as *mut CellClass);
                        if (((*cellptr).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32))
                            && ((*(unsafe { OverlayTypeClass::As_Reference((*cellptr).Overlay) }))
                                .IsHigh
                                != 0)
                        {
                            forced = true;
                            self.Coord = {
                                coord =
                                    (unsafe { Cell_Coord_32((unsafe { Coord_Cell_53(coord) })) });
                                coord
                            };
                        }
                    }
                    if (((*self.Class).IsAntiAircraft != 0)
                        && (!(unsafe { As_Aircraft_113(self.TarCom, true) }).is_null()))
                        && ((unsafe {
                            let _target: i32 = self.TarCom;
                            AbstractClass::Distance_14((self as *mut BulletClass), _target)
                        }) < (128))
                    {
                        forced = true;
                        if (((unsafe {
                            BulletClass::to_BulletType(&raw const (*(self as *mut BulletClass)))
                        }) as i32)
                            == (BulletType_BULLET_TOW as i32))
                        {
                            self.Strength =
                                ((self.Strength as i32) + ((self.Strength as i32) / (3))) as i16;
                        } else {
                            self.Strength =
                                ((self.Strength as i32) + ((self.Strength as i32) / (2))) as i16;
                        }
                    }
                    if (!(forced))
                        && (((*self.Class).IsDropping != 0)
                            || (!(unsafe {
                                FuseClass::Fuse_Checkup((self as *mut BulletClass), coord)
                            })))
                    {
                        self.Coord = coord;
                        (unsafe { self.Mark(MarkType_MARK_CHANGE) });
                        if (((unsafe {
                            BulletClass::to_BulletType(&raw const (*(self as *mut BulletClass)))
                        }) as i32)
                            == (BulletType_BULLET_BULLET as i32))
                        {
                            if ((self.Strength as i32) > (5)) {
                                self.Strength.postfix_dec();
                            }
                        }
                    } else {
                        (unsafe { self.Mark(MarkType_MARK_CHANGE) });
                        if (((!(forced)) && (!((*self.Class).IsArcing != 0)))
                            && (!((*self.Class).IsHoming != 0)))
                            && ((unsafe { FuseClass::Fuse_Target((self as *mut BulletClass)) })
                                != 0)
                        {
                            self.Coord =
                                (unsafe { FuseClass::Fuse_Target((self as *mut BulletClass)) });
                        }
                        if (!(unsafe { Is_Target_Aircraft_15(self.TarCom) }))
                            || (((unsafe {
                                AircraftClass::In_Which_Layer(
                                    &raw const (*(unsafe { As_Aircraft_113(self.TarCom, true) })
                                        .cast_const()),
                                )
                            }) as i32)
                                == (LayerType_LAYER_GROUND as i32))
                        {
                            (unsafe {
                                let _coord: u32 = self.Coord;
                                let _strength: i32 = (self.Strength as i32);
                                let _source: *mut TechnoClass = self.Payback;
                                let _warhead: WarheadType = (*self.Class).Warhead;
                                Explosion_Damage_118(_coord, _strength, _source, _warhead)
                            });
                        } else {
                            if ((unsafe {
                                let _target: i32 = self.TarCom;
                                AbstractClass::Distance_14((self as *mut BulletClass), _target)
                            }) < (128))
                            {
                                let object: *mut AircraftClass =
                                    (unsafe { As_Aircraft_113(self.TarCom, true) });
                                let str: i32 = (self.Strength as i32);
                                if !(object).is_null() {
                                    (unsafe {
                                        let _warhead: WarheadType = (*self.Class).Warhead;
                                        let _source: *mut TechnoClass = self.Payback;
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
                        if ((*self.Class).IsInvisible != 0) {
                            self.Coord = (unsafe { Coord_Scatter_65(self.Coord, 32_u32, false) });
                        }
                        if (((*self.Class).Explosion as i32) != (AnimType_ANIM_NONE as i32)) {
                            let newanim: *mut AnimClass = {
                                let __p: *mut AnimClass =
                                    Box::leak(Box::new(<AnimClass>::zero_init()));
                                AnimClass::construct_2(
                                    __p,
                                    (*self.Class).Explosion,
                                    self.Coord,
                                    0_u8,
                                    (1 as libc::c_char),
                                );
                                __p
                            };
                            if !(newanim).is_null() {
                                (unsafe {
                                    AnimClass::Sort_Above(&raw mut (*newanim), self.TarCom)
                                });
                            }
                            if ((!(newanim).is_null())
                                && (((*self.Class).Explosion as i32)
                                    == (AnimType_ANIM_ATOM_BLAST as i32)))
                                && (((*newanim).OwnerHouse as i32)
                                    == (HousesType_HOUSE_NONE as i32))
                            {
                                if ((!(self.Payback).is_null())
                                    && (!((*self.Payback).House).is_null()))
                                    && (!((*(*self.Payback).House).Class).is_null())
                                {
                                    (unsafe {
                                        AnimClass::Set_Owner(
                                            &raw mut (*newanim),
                                            (*(*(*self.Payback).House).Class).House,
                                        )
                                    });
                                }
                            }
                        }
                        (unsafe { AbstractClass::Delete_This((self as *mut BulletClass)) });
                        return;
                    }
                    break 'switch;
                }
            }
        };
    }
}
impl BulletClass {
    unsafe fn Draw_It(&mut self, x: i32, y: i32, window: WindowNumberType) {
        let facing: i32 = (unsafe {
            Facing_To_32_43((unsafe { FacingClass::to_u8(&raw const self.PrimaryFacing) }))
        });
        if ((*self.Class).IsInvisible != 0) {
            return;
        }
        let shapeptr: *const ::libc::c_void =
            (unsafe { ObjectTypeClass::Get_Image_Data(&raw const (*self.Class)) });
        if !(!(shapeptr).is_null()) {
            return;
        }
        let shapenum: i32 = 0;
        if !((*self.Class).IsFaceless != 0) {
            shapenum = ((*std::cell::LazyCell::force_mut(&mut *&raw mut BodyShape_92))
                [(facing) as usize] as i32);
        }
        if (((unsafe { BulletClass::to_BulletType(&raw const (*(self as *mut BulletClass))) })
            as i32)
            == (BulletType_BULLET_NAPALM as i32))
        {
            shapenum += ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_74)) % (6));
        }
        if (((unsafe { BulletClass::to_BulletType(&raw const (*(self as *mut BulletClass))) })
            as i32)
            == (BulletType_BULLET_GRENADE as i32))
        {
            shapenum += ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_74)) % (8));
        }
        if (self.Altitude != 0) {
            (unsafe {
                CC_Draw_Shape_115(
                    shapeptr,
                    shapenum,
                    x,
                    y,
                    window,
                    ((((512) | (32)) | (16)) | (256)),
                    std::ptr::null(),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut FadingShade_84)).as_mut_ptr()
                        as *const ::libc::c_void),
                )
            });
            y -= (unsafe { Lepton_To_Pixel_33(self.Altitude) });
        }
        let flags: i32 = 0;
        if ((*self.Class).IsTranslucent != 0) {
            flags = 4096;
        }
        (unsafe {
            CC_Draw_Shape_116(
                (self as *mut BulletClass),
                shapeptr,
                shapenum,
                x,
                y,
                window,
                (((flags) | (32)) | (16)),
                std::ptr::null(),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut UnitShadow_85)).as_mut_ptr()
                    as *const ::libc::c_void),
                (anon_20_DIR_N as u8),
                256,
                0,
                0,
            )
        });
    }
}
impl BulletClass {
    pub unsafe fn Init() {
        let mut ptr: *mut BulletClass = std::ptr::null_mut();
        (unsafe {
            BulletPoolClass::Free_All(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_111)),
            )
        });
        ptr = {
            let __p: *mut BulletClass = Box::leak(Box::new(<BulletClass>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut VTable_112)) =
            (*(((ptr as *mut libc::c_char)
                .offset((::std::mem::size_of::<AbstractClass>()) as isize)
                .offset(-((4) as isize))) as *mut *mut ::libc::c_void)
                .offset((0) as isize));
        {
            let __p = ptr;
            if !__p.is_null() {
                DestructibleUnsafe::destroy(__p);
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl BulletClass {
    unsafe fn Detach(&mut self, target: i32, all: bool) {
        let obj: *mut ObjectClass = (unsafe { As_Object_114(target, true) });
        if ((obj) == (self.Payback)) {
            self.Payback = std::ptr::null_mut();
        }
        if (all) && ((target) == (self.TarCom)) {
            self.TarCom = (0 as i32);
        }
    }
}
impl BulletClass {
    unsafe fn Unlimbo(&mut self, coord: u32, dir: u8) -> bool {
        if (unsafe {
            ObjectClass::Unlimbo((self as *mut BulletClass), coord, (anon_20_DIR_N as u8))
        }) {
            let tcoord: u32 = (unsafe { As_Coord_81(self.TarCom) });
            if (!((*self.Class).IsHoming != 0)) && (!((*self.Class).IsDropping != 0)) {
                dir = (unsafe { AbstractClass::Direction_11((self as *mut BulletClass), tcoord) });
            }
            if ((self.IsInaccurate != 0) || ((*self.Class).IsInaccurate != 0))
                || (((unsafe { Is_Target_Cell_8(self.TarCom) })
                    || (unsafe { Is_Target_Infantry_9(self.TarCom) }))
                    && ((((*self.Class).Warhead as i32) == (WarheadType_WARHEAD_AP as i32))
                        || ((*self.Class).IsFueled != 0)))
            {
                if ((*self.Class).IsHoming != 0) || ((*self.Class).IsArcing != 0) {
                    let scatterdist: i32 = ((unsafe { Distance_54(coord, tcoord) }) / (3));
                    scatterdist = (if ((scatterdist) < (512)) {
                        (scatterdist)
                    } else {
                        (512)
                    });
                    if (((unsafe {
                        BulletClass::to_BulletType(&raw const (*(self as *mut BulletClass)))
                    }) as i32)
                        == (BulletType_BULLET_GRENADE as i32))
                    {
                        scatterdist = ((unsafe { Distance_54(coord, tcoord) }) / (4));
                        scatterdist = (if ((scatterdist) < (128)) {
                            (scatterdist)
                        } else {
                            (128)
                        });
                    }
                    dir = ((((dir as i32) + ((unsafe { Random_Pick_56(0, 10) }) - (5))) & (255))
                        as u8);
                    tcoord = (unsafe {
                        Coord_Scatter_65(
                            tcoord,
                            ((unsafe { Random_Pick_56(0, scatterdist) }) as u32),
                            false,
                        )
                    });
                } else {
                    tcoord = (unsafe {
                        Coord_Move_64(tcoord, dir, ((unsafe { Random_Pick_56(0, 256) }) as u16))
                    });
                }
                if !(self.Payback).is_null() {
                    if (!(unsafe {
                        TechnoClass::In_Range(&raw const (*(self.Payback).cast_const()), tcoord, 0)
                    })) && (!(unsafe {
                        TechnoClass::In_Range(&raw const (*(self.Payback).cast_const()), tcoord, 1)
                    })) {
                        tcoord = (unsafe {
                            let _start: u32 = tcoord;
                            let _dir: u8 = (unsafe { Direction_48(tcoord, self.Coord) });
                            let _distance: u16 = (((unsafe {
                                AbstractClass::Distance_15((self as *mut BulletClass), tcoord)
                            }) - (if ((unsafe {
                                TechnoClass::Weapon_Range(
                                    &raw const (*(self.Payback).cast_const()),
                                    0,
                                )
                            }) > (unsafe {
                                TechnoClass::Weapon_Range(
                                    &raw const (*(self.Payback).cast_const()),
                                    1,
                                )
                            })) {
                                (unsafe {
                                    TechnoClass::Weapon_Range(
                                        &raw const (*(self.Payback).cast_const()),
                                        0,
                                    )
                                })
                            } else {
                                (unsafe {
                                    TechnoClass::Weapon_Range(
                                        &raw const (*(self.Payback).cast_const()),
                                        1,
                                    )
                                })
                            })) as u16);
                            Coord_Move_64(_start, _dir, _distance)
                        });
                    }
                }
            }
            if (((*self.Class).MaxSpeed as i32) == (MPHType_MPH_LIGHT_SPEED as i32))
                && ((*self.Class).IsInvisible != 0)
            {
                self.Coord = tcoord;
            }
            let range: i32 = 255;
            if !((*self.Class).Range != 0) {
                if !((*self.Class).IsDropping != 0) {
                    range = (((unsafe { Distance_54(tcoord, self.Coord) })
                        / ((*self.Class).MaxSpeed as i32))
                        + (4));
                }
            } else {
                range = (*self.Class).Range;
            }
            let speed: i32 = ((*self.Class).MaxSpeed as i32);
            if ((speed) == (MPHType_MPH_LIGHT_SPEED as i32)) {
                speed = (MPHType_MPH_IMMOBILE as i32);
            }
            if ((*self.Class).IsArcing != 0) {
                speed = (((*self.Class).MaxSpeed as i32)
                    + ((unsafe {
                        AbstractClass::Distance_15((self as *mut BulletClass), tcoord)
                    }) >> (5)));
                speed = (if ((speed) > (25)) { (speed) } else { (25) });
            }
            if !((*self.Class).IsDropping != 0) {
                (unsafe {
                    FlyClass::Fly_Speed((self as *mut BulletClass), 255, ((speed) as MPHType))
                });
            }
            (unsafe {
                let _location: u32 = self.Coord;
                let _arming: i32 =
                    (if (!((unsafe { As_Aircraft_113(self.TarCom, true) }).is_null())) {
                        0
                    } else {
                        (*self.Class).Arming
                    });
                FuseClass::Arm_Fuse(
                    (self as *mut BulletClass),
                    _location,
                    tcoord,
                    range,
                    _arming,
                )
            });
            self.Altitude = 0;
            self.Riser = 0_i8;
            if ((*self.Class).IsArcing != 0) {
                self.Altitude = 1;
                self.Riser = (((((unsafe {
                    AbstractClass::Distance_15((self as *mut BulletClass), tcoord)
                }) / (2))
                    / ((speed) + (1)))
                    * (3)) as i8);
                self.Riser = (if (((self.Riser) as i32) > ((10_i8) as i32)) {
                    (self.Riser)
                } else {
                    (10_i8)
                });
            }
            if ((*self.Class).IsDropping != 0) {
                self.Altitude = (unsafe { Pixel_To_Lepton_34(24) });
                self.Riser = 0_i8;
            }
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
    unsafe fn As_Target(&self) -> i32 {
        return (unsafe {
            Build_Target_5(
                KindType_KIND_BULLET,
                (unsafe {
                    BulletPoolClass::ID(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_111)),
                        (self as *const BulletClass),
                    )
                }),
            )
        });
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
pub static mut Frame_74: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut GameActive_75: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut ScenarioInit_76: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut RandomPickCalls_55: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Rule_77: std::cell::LazyCell<RulesStub> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: RulesStub = <RulesStub>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Session_78: std::cell::LazyCell<SessionStub> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: SessionStub = <SessionStub>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut PlayerPtr_79: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut Map_88: std::cell::LazyCell<MapClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: MapClass = <MapClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Logic_89: std::cell::LazyCell<LogicStub> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: LogicStub = <LogicStub>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut StubMapCells_83: std::cell::LazyCell<[CellClass; 16384]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16384, _>(|_| {
            let mut __v: CellClass = <CellClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut FadingShade_84: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 256] });
pub static mut UnitShadow_85: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 256] });
pub static mut TranslucentTable_86: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 256] });
pub static mut WhiteTranslucentTable_87: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 256] });
pub static mut BodyShape_92: std::cell::LazyCell<[i16; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16; 32] });
pub static mut DrawShapeCalls_94: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawShapeLastX_95: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawShapeLastY_96: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawShapeLastNum_97: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawShapeLastWindow_98: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawShapeLastFlags_99: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawShapeLastShape_100: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut DrawShapeLastFading_101: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut DrawShapeLastGhost_102: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut DrawShapeLastObj_103: std::cell::LazyCell<*const ObjectClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut ExplosionCalls_104: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ExplosionLastCoord_105: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut ExplosionLastStrength_106: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ExplosionLastWarhead_107: std::cell::LazyCell<WarheadType> =
    std::cell::LazyCell::new(|| unsafe { WarheadType_WARHEAD_NONE });
pub static mut ExplosionLastSource_108: std::cell::LazyCell<*mut TechnoClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut GlyphXPrintCalls_109: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ShortenCalls_120: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ExplosionVictim_121: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut BULLET_POOL_SLOTS_122: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 32 });
pub static mut BulletStorage_123: std::cell::LazyCell<[[u8; 264]; 32]> =
    std::cell::LazyCell::new(|| unsafe { [[0_u8; 264]; 32] });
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
pub static mut OverlayTypeSlots_131: std::cell::LazyCell<[OverlayTypeClass; 64]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut FixtureRegistry_132: std::cell::LazyCell<[*mut ObjectClass; 128]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 128] });
pub static mut FixtureRegistryCount_133: std::cell::LazyCell<i32> =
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
pub static mut Bullets_111: std::cell::LazyCell<BulletPoolClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BulletPoolClass = <BulletPoolClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub unsafe fn BulletStub_TypeSlot_134(mut id: i32) -> *mut BulletTypeClass {
    if ((id) < (0)) || ((id) >= (32)) {
        return std::ptr::null_mut();
    }
    return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BulletTypeSlots_130))
        [(id) as usize] as *mut BulletTypeClass);
}
impl BulletTypeClass {
    pub unsafe fn As_Reference(mut type_: BulletType) -> *const BulletTypeClass {
        let mut idx: i32 = (type_ as i32);
        if ((idx) < (0)) {
            idx = 0;
        }
        if ((idx) >= (32)) {
            idx = 31;
        }
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut BulletTypeSlots_130))
            [(idx) as usize]);
    }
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
pub static mut Anims_110: std::cell::LazyCell<AnimPoolClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimPoolClass = <AnimPoolClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut AnimDummyStorage_135: std::cell::LazyCell<[u8; 216]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 216] });
impl AnimClass {
    pub unsafe fn operator_new(mut _a0: usize) -> *mut ::libc::c_void {
        let mut ptr: *mut ::libc::c_void = (unsafe {
            AnimPoolClass::Allocate(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_110)),
            )
        });
        if !((ptr).is_null()) {
            (unsafe { AbstractClass::Set_Active(&raw mut (*(ptr as *mut AnimClass))) });
        } else {
            (unsafe { GlyphX_Debug_Print_136(c"AnimClass::operator new FAILED".as_ptr()) });
            return ((*std::cell::LazyCell::force_mut(&mut *&raw mut AnimDummyStorage_135))
                .as_mut_ptr() as *mut ::libc::c_void);
        }
        return (ptr);
    }
}
impl AnimClass {}
impl OverlayTypeClass {
    pub unsafe fn As_Reference(mut type_: OverlayType) -> *mut OverlayTypeClass {
        let mut idx: i32 = ((type_ as i32) + (1));
        if ((idx) < (0)) {
            idx = 0;
        }
        if ((idx) >= (64)) {
            idx = 63;
        }
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypeSlots_131))
            [(idx) as usize]);
    }
}
pub unsafe fn BulletStub_OverlaySlot_137(mut type_: i32) -> *mut OverlayTypeClass {
    let mut idx: i32 = ((type_) + (1));
    if ((idx) < (0)) || ((idx) >= (64)) {
        return std::ptr::null_mut();
    }
    return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypeSlots_131))
        [(idx) as usize] as *mut OverlayTypeClass);
}
pub unsafe fn Stub_RegisterObject_138(mut obj: *mut ObjectClass) {
    if (obj).is_null() {
        return;
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i)
            < (*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistryCount_133)))
        {
            'for_body: {
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistry_132))
                    [(i) as usize])
                    == (obj))
                {
                    return;
                }
            }
            i.postfix_inc();
        }
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistryCount_133)) < (128)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistry_132))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistryCount_133))
                .postfix_inc()) as usize] = obj;
    }
}
pub unsafe fn Stub_UnregisterObject_139(mut obj: *mut ObjectClass) {
    {
        let mut i: i32 = 0;
        'loop_: while ((i)
            < (*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistryCount_133)))
        {
            'for_body: {
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistry_132))
                    [(i) as usize])
                    == (obj))
                {
                    {
                        let mut j: i32 = ((i) + (1));
                        'loop_: while ((j)
                            < (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut FixtureRegistryCount_133,
                            )))
                        {
                            'for_body: {
                                (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut FixtureRegistry_132,
                                ))[((j) - (1)) as usize] = (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut FixtureRegistry_132,
                                ))[(j) as usize];
                            }
                            j.postfix_inc();
                        }
                    }
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistryCount_133))
                        .postfix_dec();
                    return;
                }
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn Stub_ResetRegistry_140() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistryCount_133)) = 0;
}
pub unsafe fn StubKind_To_RTTI_141(mut kind: KindType) -> RTTIType {
    'switch: {
        match { (kind as i32) } {
            __v if __v == (KindType_KIND_UNIT as i32) => {
                return (RTTIType_RTTI_UNIT);
            }
            __v if __v == (KindType_KIND_INFANTRY as i32) => {
                return (RTTIType_RTTI_INFANTRY);
            }
            __v if __v == (KindType_KIND_AIRCRAFT as i32) => {
                return (RTTIType_RTTI_AIRCRAFT);
            }
            __v if __v == (KindType_KIND_BUILDING as i32) => {
                return (RTTIType_RTTI_BUILDING);
            }
            __v if __v == (KindType_KIND_TERRAIN as i32) => {
                return (RTTIType_RTTI_TERRAIN);
            }
            __v if __v == (KindType_KIND_ANIMATION as i32) => {
                return (RTTIType_RTTI_ANIM);
            }
            __v if __v == (KindType_KIND_BULLET as i32) => {
                return (RTTIType_RTTI_BULLET);
            }
            _ => {
                return (RTTIType_RTTI_NONE);
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Registry_Find_142(mut target: i32) -> *mut ObjectClass {
    let mut kind: KindType = (unsafe { Target_Kind_6(target) });
    let mut val: i32 = ((unsafe { Target_Value_7(target) }) as i32);
    if ((kind as i32) == (KindType_KIND_BULLET as i32)) {
        return (unsafe {
            BulletPoolClass::Raw_Ptr(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_111)),
                val,
            )
        });
    }
    if ((kind as i32) == (KindType_KIND_ANIMATION as i32)) {
        if ((val) >= (1))
            && ((val) <= (*std::cell::LazyCell::force_mut(&mut *&raw mut ANIM_POOL_SLOTS_126)))
        {
            return ((*std::cell::LazyCell::force_mut(&mut *&raw mut AnimStorage_127))
                [((val) - (1)) as usize]
                .as_mut_ptr() as *mut ObjectClass);
        }
        return std::ptr::null_mut();
    }
    let mut rtti: RTTIType = (unsafe { StubKind_To_RTTI_141(kind) });
    {
        let mut i: i32 = 0;
        'loop_: while ((i)
            < (*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistryCount_133)))
        {
            'for_body: {
                let mut obj: *mut ObjectClass =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistry_132))
                        [(i) as usize];
                if (((*obj).RTTI as i32) == (rtti as i32)) && (((*obj).ID) == (val)) {
                    return (obj);
                }
            }
            i.postfix_inc();
        }
    }
    return std::ptr::null_mut();
}
pub unsafe fn As_Object_114(mut target: i32, mut check_active: bool) -> *mut ObjectClass {
    let mut object: *mut ObjectClass = (unsafe { Registry_Find_142(target) });
    if ((check_active) && (!((object).is_null()))) && (!((*object).IsActive != 0)) {
        object = std::ptr::null_mut();
    }
    return (object);
}
pub unsafe fn As_Aircraft_113(mut target: i32, mut check_active: bool) -> *mut AircraftClass {
    let mut aircraft: *mut AircraftClass = if (unsafe { Is_Target_Aircraft_15(target) }) {
        ((unsafe { Registry_Find_142(target) }) as *mut AircraftClass)
    } else {
        std::ptr::null_mut()
    };
    if ((check_active) && (!((aircraft).is_null()))) && (!((*aircraft).IsActive != 0)) {
        aircraft = std::ptr::null_mut();
    }
    return (aircraft);
}
pub unsafe fn As_Building_93(mut target: i32, mut check_active: bool) -> *mut BuildingClass {
    let mut building: *mut BuildingClass = if (unsafe { Is_Target_Building_13(target) }) {
        ((unsafe { Registry_Find_142(target) }) as *mut BuildingClass)
    } else {
        std::ptr::null_mut()
    };
    if ((check_active) && (!((building).is_null()))) && (!((*building).IsActive != 0)) {
        building = std::ptr::null_mut();
    }
    return (building);
}
pub unsafe fn Target_Legal_117(mut target: i32) -> bool {
    if ((target) == (0 as i32)) {
        return (false);
    }
    let mut obj: *mut ObjectClass = (unsafe { As_Object_114(target, false) });
    if !(obj).is_null() {
        return (((*obj).IsActive as i32) != (0));
    }
    return (true);
}
pub unsafe fn As_Coord_81(mut target: i32) -> u32 {
    if (unsafe { Target_Legal_117(target) }) {
        if (unsafe { Is_Target_Cell_8(target) }) {
            return (unsafe { Cell_Coord_32(((unsafe { Target_Value_7(target) }) as i16)) });
        }
        let mut obj: *mut ObjectClass = (unsafe { As_Object_114(target, true) });
        if !((obj).is_null()) {
            return (unsafe { ObjectClass::Target_Coord(&raw const (*(obj).cast_const())) });
        }
    }
    return (0_u32);
}
pub unsafe fn Shorten_Attached_Anims_91(mut obj: *mut ObjectClass) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ShortenCalls_120)).postfix_inc();
    if (obj).is_null() {
        return;
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i)
            < (unsafe {
                AnimPoolClass::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_110)),
                )
            }))
        {
            'for_body: {
                let mut anim: *mut AnimClass = (unsafe {
                    AnimPoolClass::Ptr(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_110)),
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
pub unsafe fn CC_Draw_Shape_115(
    mut shapefile: *const ::libc::c_void,
    mut shapenum: i32,
    mut x: i32,
    mut y: i32,
    mut window: WindowNumberType,
    mut flags: i32,
    mut fadingdata: *const ::libc::c_void,
    mut ghostdata: *const ::libc::c_void,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeCalls_94)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastObj_103)) = std::ptr::null();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastShape_100)) = shapefile;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastNum_97)) = shapenum;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastX_95)) = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastY_96)) = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastWindow_98)) = (window as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastFlags_99)) = flags;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastFading_101)) = fadingdata;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastGhost_102)) = ghostdata;
}
pub unsafe fn CC_Draw_Shape_116(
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeCalls_94)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastObj_103)) = object;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastShape_100)) = shapefile;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastNum_97)) = shapenum;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastX_95)) = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastY_96)) = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastWindow_98)) = (window as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastFlags_99)) = flags;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastFading_101)) = fadingdata;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastGhost_102)) = ghostdata;
}
pub unsafe fn Explosion_Damage_118(
    mut coord: u32,
    mut strength: i32,
    mut source: *mut TechnoClass,
    mut warhead: WarheadType,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ExplosionCalls_104)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ExplosionLastCoord_105)) = coord;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ExplosionLastStrength_106)) = strength;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ExplosionLastSource_108)) = source;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ExplosionLastWarhead_107)) = warhead;
    if !((*std::cell::LazyCell::force_mut(&mut *&raw mut ExplosionVictim_121)).is_null()) {
        (*((*std::cell::LazyCell::force_mut(&mut *&raw mut ExplosionVictim_121))
            as *mut ObjectClass))
            .IsActive = (false as u32);
    }
}
pub unsafe fn GlyphX_Debug_Print_136(mut message: *const libc::c_char) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GlyphXPrintCalls_109)).postfix_inc();
}
pub unsafe fn BulletStub_SetExplosionVictim_143(mut victim: *mut ::libc::c_void) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ExplosionVictim_121)) = victim;
}
impl AbstractClass {
    pub unsafe fn Delete_This(this: *mut Self) {
        let mut this_ptr: *mut u32 = (this as *mut u32);
        let mut vtable_ptr: u32 = (*this_ptr);
        {
            let __p = this;
            if !__p.is_null() {
                DestructibleUnsafe::destroy(__p);
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*this_ptr) = vtable_ptr;
    }
}
impl BulletClass {
    pub unsafe fn Validate(this: *const Self) -> i32 {
        return (1);
    }
}
impl BulletClass {
    unsafe fn Code_Pointers(&mut self) {}
}
impl BulletClass {
    unsafe fn Decode_Pointers(&mut self) {}
}
unsafe impl AbstractTypeClass for ObjectTypeClass {
    unsafe fn Coord_Fixup(&self, coord: u32) -> u32 {
        return (coord);
    }
}
unsafe impl ObjectClass for BulletClass {
    unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_BULLET;
    }
    unsafe fn Assign_Target(&mut self, target: i32) {
        self.TarCom = target;
    }
    unsafe fn Unlimbo(&mut self, coord: u32, dir: u8) -> bool {
        if (unsafe {
            ObjectClass::Unlimbo((self as *mut BulletClass), coord, (anon_20_DIR_N as u8))
        }) {
            let tcoord: u32 = (unsafe { As_Coord_81(self.TarCom) });
            if (!((*self.Class).IsHoming != 0)) && (!((*self.Class).IsDropping != 0)) {
                dir = (unsafe { AbstractClass::Direction_11((self as *mut BulletClass), tcoord) });
            }
            if ((self.IsInaccurate != 0) || ((*self.Class).IsInaccurate != 0))
                || (((unsafe { Is_Target_Cell_8(self.TarCom) })
                    || (unsafe { Is_Target_Infantry_9(self.TarCom) }))
                    && ((((*self.Class).Warhead as i32) == (WarheadType_WARHEAD_AP as i32))
                        || ((*self.Class).IsFueled != 0)))
            {
                if ((*self.Class).IsHoming != 0) || ((*self.Class).IsArcing != 0) {
                    let scatterdist: i32 = ((unsafe { Distance_54(coord, tcoord) }) / (3));
                    scatterdist = (if ((scatterdist) < (512)) {
                        (scatterdist)
                    } else {
                        (512)
                    });
                    if (((unsafe {
                        BulletClass::to_BulletType(&raw const (*(self as *mut BulletClass)))
                    }) as i32)
                        == (BulletType_BULLET_GRENADE as i32))
                    {
                        scatterdist = ((unsafe { Distance_54(coord, tcoord) }) / (4));
                        scatterdist = (if ((scatterdist) < (128)) {
                            (scatterdist)
                        } else {
                            (128)
                        });
                    }
                    dir = ((((dir as i32) + ((unsafe { Random_Pick_56(0, 10) }) - (5))) & (255))
                        as u8);
                    tcoord = (unsafe {
                        Coord_Scatter_65(
                            tcoord,
                            ((unsafe { Random_Pick_56(0, scatterdist) }) as u32),
                            false,
                        )
                    });
                } else {
                    tcoord = (unsafe {
                        Coord_Move_64(tcoord, dir, ((unsafe { Random_Pick_56(0, 256) }) as u16))
                    });
                }
                if !(self.Payback).is_null() {
                    if (!(unsafe {
                        TechnoClass::In_Range(&raw const (*(self.Payback).cast_const()), tcoord, 0)
                    })) && (!(unsafe {
                        TechnoClass::In_Range(&raw const (*(self.Payback).cast_const()), tcoord, 1)
                    })) {
                        tcoord = (unsafe {
                            let _start: u32 = tcoord;
                            let _dir: u8 = (unsafe { Direction_48(tcoord, self.Coord) });
                            let _distance: u16 = (((unsafe {
                                AbstractClass::Distance_15((self as *mut BulletClass), tcoord)
                            }) - (if ((unsafe {
                                TechnoClass::Weapon_Range(
                                    &raw const (*(self.Payback).cast_const()),
                                    0,
                                )
                            }) > (unsafe {
                                TechnoClass::Weapon_Range(
                                    &raw const (*(self.Payback).cast_const()),
                                    1,
                                )
                            })) {
                                (unsafe {
                                    TechnoClass::Weapon_Range(
                                        &raw const (*(self.Payback).cast_const()),
                                        0,
                                    )
                                })
                            } else {
                                (unsafe {
                                    TechnoClass::Weapon_Range(
                                        &raw const (*(self.Payback).cast_const()),
                                        1,
                                    )
                                })
                            })) as u16);
                            Coord_Move_64(_start, _dir, _distance)
                        });
                    }
                }
            }
            if (((*self.Class).MaxSpeed as i32) == (MPHType_MPH_LIGHT_SPEED as i32))
                && ((*self.Class).IsInvisible != 0)
            {
                self.Coord = tcoord;
            }
            let range: i32 = 255;
            if !((*self.Class).Range != 0) {
                if !((*self.Class).IsDropping != 0) {
                    range = (((unsafe { Distance_54(tcoord, self.Coord) })
                        / ((*self.Class).MaxSpeed as i32))
                        + (4));
                }
            } else {
                range = (*self.Class).Range;
            }
            let speed: i32 = ((*self.Class).MaxSpeed as i32);
            if ((speed) == (MPHType_MPH_LIGHT_SPEED as i32)) {
                speed = (MPHType_MPH_IMMOBILE as i32);
            }
            if ((*self.Class).IsArcing != 0) {
                speed = (((*self.Class).MaxSpeed as i32)
                    + ((unsafe {
                        AbstractClass::Distance_15((self as *mut BulletClass), tcoord)
                    }) >> (5)));
                speed = (if ((speed) > (25)) { (speed) } else { (25) });
            }
            if !((*self.Class).IsDropping != 0) {
                (unsafe {
                    FlyClass::Fly_Speed((self as *mut BulletClass), 255, ((speed) as MPHType))
                });
            }
            (unsafe {
                let _location: u32 = self.Coord;
                let _arming: i32 =
                    (if (!((unsafe { As_Aircraft_113(self.TarCom, true) }).is_null())) {
                        0
                    } else {
                        (*self.Class).Arming
                    });
                FuseClass::Arm_Fuse(
                    (self as *mut BulletClass),
                    _location,
                    tcoord,
                    range,
                    _arming,
                )
            });
            self.Altitude = 0;
            self.Riser = 0_i8;
            if ((*self.Class).IsArcing != 0) {
                self.Altitude = 1;
                self.Riser = (((((unsafe {
                    AbstractClass::Distance_15((self as *mut BulletClass), tcoord)
                }) / (2))
                    / ((speed) + (1)))
                    * (3)) as i8);
                self.Riser = (if (((self.Riser) as i32) > ((10_i8) as i32)) {
                    (self.Riser)
                } else {
                    (10_i8)
                });
            }
            if ((*self.Class).IsDropping != 0) {
                self.Altitude = (unsafe { Pixel_To_Lepton_34(24) });
                self.Riser = 0_i8;
            }
            self.PrimaryFacing = {
                let mut __v: FacingClass = <FacingClass>::zero_init();
                FacingClass::construct_1(&raw mut __v, dir);
                __v
            };
            return (true);
        }
        return (false);
    }
    unsafe fn In_Which_Layer(&self) -> LayerType {
        return LayerType_LAYER_TOP;
    }
    unsafe fn Class_Of(&self) -> *const ObjectTypeClass {
        return &(*self.Class);
    }
    unsafe fn Detach(&mut self, target: i32, all: bool) {
        let obj: *mut ObjectClass = (unsafe { As_Object_114(target, true) });
        if ((obj) == (self.Payback)) {
            self.Payback = std::ptr::null_mut();
        }
        if (all) && ((target) == (self.TarCom)) {
            self.TarCom = (0 as i32);
        }
    }
    unsafe fn Draw_It(&mut self, x: i32, y: i32, window: WindowNumberType) {
        let facing: i32 = (unsafe {
            Facing_To_32_43((unsafe { FacingClass::to_u8(&raw const self.PrimaryFacing) }))
        });
        if ((*self.Class).IsInvisible != 0) {
            return;
        }
        let shapeptr: *const ::libc::c_void =
            (unsafe { ObjectTypeClass::Get_Image_Data(&raw const (*self.Class)) });
        if !(!(shapeptr).is_null()) {
            return;
        }
        let shapenum: i32 = 0;
        if !((*self.Class).IsFaceless != 0) {
            shapenum = ((*std::cell::LazyCell::force_mut(&mut *&raw mut BodyShape_92))
                [(facing) as usize] as i32);
        }
        if (((unsafe { BulletClass::to_BulletType(&raw const (*(self as *mut BulletClass))) })
            as i32)
            == (BulletType_BULLET_NAPALM as i32))
        {
            shapenum += ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_74)) % (6));
        }
        if (((unsafe { BulletClass::to_BulletType(&raw const (*(self as *mut BulletClass))) })
            as i32)
            == (BulletType_BULLET_GRENADE as i32))
        {
            shapenum += ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_74)) % (8));
        }
        if (self.Altitude != 0) {
            (unsafe {
                CC_Draw_Shape_115(
                    shapeptr,
                    shapenum,
                    x,
                    y,
                    window,
                    ((((512) | (32)) | (16)) | (256)),
                    std::ptr::null(),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut FadingShade_84)).as_mut_ptr()
                        as *const ::libc::c_void),
                )
            });
            y -= (unsafe { Lepton_To_Pixel_33(self.Altitude) });
        }
        let flags: i32 = 0;
        if ((*self.Class).IsTranslucent != 0) {
            flags = 4096;
        }
        (unsafe {
            CC_Draw_Shape_116(
                (self as *mut BulletClass),
                shapeptr,
                shapenum,
                x,
                y,
                window,
                (((flags) | (32)) | (16)),
                std::ptr::null(),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut UnitShadow_85)).as_mut_ptr()
                    as *const ::libc::c_void),
                (anon_20_DIR_N as u8),
                256,
                0,
                0,
            )
        });
    }
    unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        if (unsafe { ObjectClass::Mark((self as *mut BulletClass), mark) }) {
            if !((*self.Class).IsInvisible != 0) {
                (unsafe {
                    let _cell: i16 = (unsafe { Coord_Cell_53(self.Coord) });
                    let _list: *const i16 = (unsafe { self.Occupy_List() });
                    DisplayClass::Refresh_Cells(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_88)),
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
        let coord: u32 = 0_u32;
        (unsafe { ObjectClass::AI((self as *mut BulletClass)) });
        let forced: bool = false;
        if ((*self.Class).IsArcing != 0) {
            self.Altitude += (self.Riser as i32);
            if ((self.Altitude) <= (0)) {
                forced = true;
            }
            if ((self.Riser as i32) > (-100_i32)) {
                self.Riser = ((self.Riser as i32) - 3) as i8;
            }
        }
        if ((*self.Class).IsDropping != 0) {
            self.Altitude += (self.Riser as i32);
            if ((self.Altitude) <= (0)) {
                forced = true;
            }
            if ((self.Riser as i32) > (-100_i32)) {
                self.Riser = ((self.Riser as i32) - 1) as i8;
            }
        }
        if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_74)) & (1)) != 0)
            && ((*self.Class).IsHoming != 0))
            && (unsafe { Target_Legal_117(self.TarCom) })
        {
            (unsafe {
                let _facing: u8 = (unsafe {
                    let _coord1: u32 = self.Coord;
                    let _coord2: u32 = (unsafe { As_Coord_81(self.TarCom) });
                    Direction256_47(_coord1, _coord2)
                });
                FacingClass::Set_Desired(&raw mut self.PrimaryFacing, _facing)
            });
        }
        coord = self.Coord;
        if ((*self.Class).IsFlameEquipped != 0) {
            if (self.IsToAnimate != 0) {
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
            self.IsToAnimate = (!(self.IsToAnimate != 0) as u32);
        }
        if ((unsafe { FacingClass::Is_Rotating(&raw const self.PrimaryFacing) }) != 0) {
            (unsafe {
                let _rate: i32 = ((*self.Class).ROT as i32);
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
                    (unsafe { AbstractClass::Delete_This((self as *mut BulletClass)) });
                    break 'switch;
                }
                _ => {
                    (unsafe { self.Mark(MarkType_MARK_CHANGE) });
                    if !((*self.Class).IsHigh != 0) {
                        let cellptr: *mut CellClass = (&mut (*(unsafe {
                            MapClass::operator_index_4(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_88)),
                                (unsafe { Coord_Cell_53(coord) }),
                            )
                        }))
                            as *mut CellClass);
                        if (((*cellptr).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32))
                            && ((*(unsafe { OverlayTypeClass::As_Reference((*cellptr).Overlay) }))
                                .IsHigh
                                != 0)
                        {
                            forced = true;
                            self.Coord = {
                                coord =
                                    (unsafe { Cell_Coord_32((unsafe { Coord_Cell_53(coord) })) });
                                coord
                            };
                        }
                    }
                    if (((*self.Class).IsAntiAircraft != 0)
                        && (!(unsafe { As_Aircraft_113(self.TarCom, true) }).is_null()))
                        && ((unsafe {
                            let _target: i32 = self.TarCom;
                            AbstractClass::Distance_14((self as *mut BulletClass), _target)
                        }) < (128))
                    {
                        forced = true;
                        if (((unsafe {
                            BulletClass::to_BulletType(&raw const (*(self as *mut BulletClass)))
                        }) as i32)
                            == (BulletType_BULLET_TOW as i32))
                        {
                            self.Strength =
                                ((self.Strength as i32) + ((self.Strength as i32) / (3))) as i16;
                        } else {
                            self.Strength =
                                ((self.Strength as i32) + ((self.Strength as i32) / (2))) as i16;
                        }
                    }
                    if (!(forced))
                        && (((*self.Class).IsDropping != 0)
                            || (!(unsafe {
                                FuseClass::Fuse_Checkup((self as *mut BulletClass), coord)
                            })))
                    {
                        self.Coord = coord;
                        (unsafe { self.Mark(MarkType_MARK_CHANGE) });
                        if (((unsafe {
                            BulletClass::to_BulletType(&raw const (*(self as *mut BulletClass)))
                        }) as i32)
                            == (BulletType_BULLET_BULLET as i32))
                        {
                            if ((self.Strength as i32) > (5)) {
                                self.Strength.postfix_dec();
                            }
                        }
                    } else {
                        (unsafe { self.Mark(MarkType_MARK_CHANGE) });
                        if (((!(forced)) && (!((*self.Class).IsArcing != 0)))
                            && (!((*self.Class).IsHoming != 0)))
                            && ((unsafe { FuseClass::Fuse_Target((self as *mut BulletClass)) })
                                != 0)
                        {
                            self.Coord =
                                (unsafe { FuseClass::Fuse_Target((self as *mut BulletClass)) });
                        }
                        if (!(unsafe { Is_Target_Aircraft_15(self.TarCom) }))
                            || (((unsafe {
                                AircraftClass::In_Which_Layer(
                                    &raw const (*(unsafe { As_Aircraft_113(self.TarCom, true) })
                                        .cast_const()),
                                )
                            }) as i32)
                                == (LayerType_LAYER_GROUND as i32))
                        {
                            (unsafe {
                                let _coord: u32 = self.Coord;
                                let _strength: i32 = (self.Strength as i32);
                                let _source: *mut TechnoClass = self.Payback;
                                let _warhead: WarheadType = (*self.Class).Warhead;
                                Explosion_Damage_118(_coord, _strength, _source, _warhead)
                            });
                        } else {
                            if ((unsafe {
                                let _target: i32 = self.TarCom;
                                AbstractClass::Distance_14((self as *mut BulletClass), _target)
                            }) < (128))
                            {
                                let object: *mut AircraftClass =
                                    (unsafe { As_Aircraft_113(self.TarCom, true) });
                                let str: i32 = (self.Strength as i32);
                                if !(object).is_null() {
                                    (unsafe {
                                        let _warhead: WarheadType = (*self.Class).Warhead;
                                        let _source: *mut TechnoClass = self.Payback;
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
                        if ((*self.Class).IsInvisible != 0) {
                            self.Coord = (unsafe { Coord_Scatter_65(self.Coord, 32_u32, false) });
                        }
                        if (((*self.Class).Explosion as i32) != (AnimType_ANIM_NONE as i32)) {
                            let newanim: *mut AnimClass = {
                                let __p: *mut AnimClass =
                                    Box::leak(Box::new(<AnimClass>::zero_init()));
                                AnimClass::construct_2(
                                    __p,
                                    (*self.Class).Explosion,
                                    self.Coord,
                                    0_u8,
                                    (1 as libc::c_char),
                                );
                                __p
                            };
                            if !(newanim).is_null() {
                                (unsafe {
                                    AnimClass::Sort_Above(&raw mut (*newanim), self.TarCom)
                                });
                            }
                            if ((!(newanim).is_null())
                                && (((*self.Class).Explosion as i32)
                                    == (AnimType_ANIM_ATOM_BLAST as i32)))
                                && (((*newanim).OwnerHouse as i32)
                                    == (HousesType_HOUSE_NONE as i32))
                            {
                                if ((!(self.Payback).is_null())
                                    && (!((*self.Payback).House).is_null()))
                                    && (!((*(*self.Payback).House).Class).is_null())
                                {
                                    (unsafe {
                                        AnimClass::Set_Owner(
                                            &raw mut (*newanim),
                                            (*(*(*self.Payback).House).Class).House,
                                        )
                                    });
                                }
                            }
                        }
                        (unsafe { AbstractClass::Delete_This((self as *mut BulletClass)) });
                        return;
                    }
                    break 'switch;
                }
            }
        };
    }
    unsafe fn Occupy_List(&self) -> *const i16 {
        switch!(match ((unsafe {
            BulletClass::to_BulletType(&raw const (*(self as *const BulletClass)))
        }) as i32)
        {
            __v if __v == (BulletType_BULLET_FLAME as i32) => {
                return (unsafe { Coord_Spillage_List_69(self.Coord, 25) });
            }
            __v if __v == (BulletType_BULLET_NUKE_UP as i32)
                || __v == (BulletType_BULLET_NUKE_DOWN as i32) =>
            {
                return (unsafe { Coord_Spillage_List_69(self.Coord, 48) });
            }
            _ => {
                if (self.Altitude != 0) {
                    let ptr: *const i16 = (unsafe { Coord_Spillage_List_69(self.Coord, 5) });
                    let index: i32 = 0;
                    let cell1: i16 = (unsafe { Coord_Cell_53(self.Coord) });
                    'loop_: while (((*ptr.offset((index) as isize)) as i32) != (32767)) {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut _list_119))
                            [(index) as usize] = (*ptr.offset((index) as isize));
                        index.postfix_inc();
                    }
                    let coord: u32 = (unsafe { XY_Coord_30(0_u16, (self.Altitude as u16)) });
                    coord = (unsafe { Coord_Sub_38(self.Coord, coord) });
                    let cell2: i16 = (unsafe { Coord_Cell_53(coord) });
                    ptr = (unsafe { Coord_Spillage_List_69(coord, 5) });
                    'loop_: while (((*ptr) as i32) != (32767)) {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut _list_119))
                            [(index.postfix_inc()) as usize] = ((((*ptr.postfix_inc()) as i32)
                            + ((cell2 as i32) - (cell1 as i32)))
                            as i16);
                    }
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _list_119))[(index) as usize] =
                        32767_i16;
                    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut _list_119))
                        .as_mut_ptr())
                    .cast_const();
                }
            }
        });
        return (unsafe { Coord_Spillage_List_69(self.Coord, 10) });
    }
    unsafe fn Overlap_List(&self) -> *const i16 {
        return (unsafe { self.Occupy_List() });
    }
    unsafe fn As_Target(&self) -> i32 {
        return (unsafe {
            Build_Target_5(
                KindType_KIND_BULLET,
                (unsafe {
                    BulletPoolClass::ID(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_111)),
                        (self as *const BulletClass),
                    )
                }),
            )
        });
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const PRECISION_24);
    std::cell::LazyCell::force(&*&raw const AdjacentCell_39);
    std::cell::LazyCell::force(&*&raw const AdjacentCoord_40);
    std::cell::LazyCell::force(&*&raw const Facing32Table_41);
    std::cell::LazyCell::force(&*&raw const Pixel2Lepton_68);
    std::cell::LazyCell::force(&*&raw const VTable_112);
    std::cell::LazyCell::force(&*&raw const Frame_74);
    std::cell::LazyCell::force(&*&raw const GameActive_75);
    std::cell::LazyCell::force(&*&raw const ScenarioInit_76);
    std::cell::LazyCell::force(&*&raw const RandomPickCalls_55);
    std::cell::LazyCell::force(&*&raw const Rule_77);
    std::cell::LazyCell::force(&*&raw const Session_78);
    std::cell::LazyCell::force(&*&raw const PlayerPtr_79);
    std::cell::LazyCell::force(&*&raw const Map_88);
    std::cell::LazyCell::force(&*&raw const Logic_89);
    std::cell::LazyCell::force(&*&raw const StubMapCells_83);
    std::cell::LazyCell::force(&*&raw const FadingShade_84);
    std::cell::LazyCell::force(&*&raw const UnitShadow_85);
    std::cell::LazyCell::force(&*&raw const TranslucentTable_86);
    std::cell::LazyCell::force(&*&raw const WhiteTranslucentTable_87);
    std::cell::LazyCell::force(&*&raw const BodyShape_92);
    std::cell::LazyCell::force(&*&raw const DrawShapeCalls_94);
    std::cell::LazyCell::force(&*&raw const DrawShapeLastX_95);
    std::cell::LazyCell::force(&*&raw const DrawShapeLastY_96);
    std::cell::LazyCell::force(&*&raw const DrawShapeLastNum_97);
    std::cell::LazyCell::force(&*&raw const DrawShapeLastWindow_98);
    std::cell::LazyCell::force(&*&raw const DrawShapeLastFlags_99);
    std::cell::LazyCell::force(&*&raw const DrawShapeLastShape_100);
    std::cell::LazyCell::force(&*&raw const DrawShapeLastFading_101);
    std::cell::LazyCell::force(&*&raw const DrawShapeLastGhost_102);
    std::cell::LazyCell::force(&*&raw const DrawShapeLastObj_103);
    std::cell::LazyCell::force(&*&raw const ExplosionCalls_104);
    std::cell::LazyCell::force(&*&raw const ExplosionLastCoord_105);
    std::cell::LazyCell::force(&*&raw const ExplosionLastStrength_106);
    std::cell::LazyCell::force(&*&raw const ExplosionLastWarhead_107);
    std::cell::LazyCell::force(&*&raw const ExplosionLastSource_108);
    std::cell::LazyCell::force(&*&raw const GlyphXPrintCalls_109);
    std::cell::LazyCell::force(&*&raw const ShortenCalls_120);
    std::cell::LazyCell::force(&*&raw const ExplosionVictim_121);
    std::cell::LazyCell::force(&*&raw const BULLET_POOL_SLOTS_122);
    std::cell::LazyCell::force(&*&raw const BulletStorage_123);
    std::cell::LazyCell::force(&*&raw const BulletSlotUsed_124);
    std::cell::LazyCell::force(&*&raw const ANIM_POOL_SLOTS_126);
    std::cell::LazyCell::force(&*&raw const AnimStorage_127);
    std::cell::LazyCell::force(&*&raw const AnimSlotUsed_128);
    std::cell::LazyCell::force(&*&raw const BulletTypeSlots_130);
    std::cell::LazyCell::force(&*&raw const OverlayTypeSlots_131);
    std::cell::LazyCell::force(&*&raw const FixtureRegistry_132);
    std::cell::LazyCell::force(&*&raw const FixtureRegistryCount_133);
    std::cell::LazyCell::force(&*&raw const Bullets_111);
    std::cell::LazyCell::force(&*&raw const Anims_110);
    std::cell::LazyCell::force(&*&raw const AnimDummyStorage_135);
}
