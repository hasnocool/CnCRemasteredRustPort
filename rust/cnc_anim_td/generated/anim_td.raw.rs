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
pub type VocType = i32;
pub const VocType_VOC_NONE: VocType = -1;
pub const VocType_VOC_COUNT: VocType = 0;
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
pub const LayerType_LAYER_GROUND: LayerType = 0;
pub const LayerType_LAYER_AIR: LayerType = 1;
pub const LayerType_LAYER_TOP: LayerType = 2;
pub const LayerType_LAYER_COUNT: LayerType = 3;
pub const LayerType_LAYER_FIRST: LayerType = 0;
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
pub type ResultType = u8;
pub const ResultType_RESULT_NONE: ResultType = 0;
pub const ResultType_RESULT_LIGHT: ResultType = 1;
pub const ResultType_RESULT_HALF: ResultType = 2;
pub const ResultType_RESULT_MAJOR: ResultType = 3;
pub const ResultType_RESULT_DESTROYED: ResultType = 4;
pub type WindowNumberType = u8;
pub const WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;
pub const WindowNumberType_WINDOW_ERROR: WindowNumberType = 1;
pub const WindowNumberType_WINDOW_TACTICAL: WindowNumberType = 2;
pub const WindowNumberType_WINDOW_MENU: WindowNumberType = 3;
pub const WindowNumberType_WINDOW_SIDEBAR: WindowNumberType = 4;
pub const WindowNumberType_WINDOW_EDITOR: WindowNumberType = 5;
pub const WindowNumberType_WINDOW_CUSTOM: WindowNumberType = 6;
pub const WindowNumberType_WINDOW_VIRTUAL: WindowNumberType = 7;
pub type GameEnum = u8;
pub const GameEnum_GAME_NORMAL: GameEnum = 0;
pub const GameEnum_GAME_MODEM: GameEnum = 1;
pub const GameEnum_GAME_NULL_MODEM: GameEnum = 2;
pub const GameEnum_GAME_IPX: GameEnum = 3;
pub const GameEnum_GAME_INTERNET: GameEnum = 4;
pub const GameEnum_GAME_GLYPHX_MULTIPLAYER: GameEnum = 5;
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
pub unsafe fn operator_add_2(mut f1: FacingType, mut f2: FacingType) -> FacingType {
    return ((((f1 as i32) + (f2 as i32)) & (7)) as FacingType);
}
pub unsafe fn operator_add_3(mut f1: FacingType, mut f2: i32) -> FacingType {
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
pub struct anon_4 {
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
    pub Sub: anon_4,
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
pub struct anon_5 {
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
    pub Sub: anon_5,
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
pub struct anon_6 {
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
    pub Sub: anon_6,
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
pub unsafe fn CNC_KindOf_7(mut rtti: RTTIType) -> i32 {
    'switch: {
        match { (rtti as i32) } {
            __v if __v == (RTTIType_RTTI_INFANTRY as i32) => {
                return (KindType_KIND_INFANTRY as i32);
            }
            __v if __v == (RTTIType_RTTI_UNIT as i32) => {
                return (KindType_KIND_UNIT as i32);
            }
            __v if __v == (RTTIType_RTTI_AIRCRAFT as i32) => {
                return (KindType_KIND_AIRCRAFT as i32);
            }
            __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                return (KindType_KIND_BUILDING as i32);
            }
            __v if __v == (RTTIType_RTTI_ANIM as i32) => {
                return (KindType_KIND_ANIMATION as i32);
            }
            __v if __v == (RTTIType_RTTI_TEAM as i32) => {
                return (KindType_KIND_TEAM as i32);
            }
            _ => {
                return (rtti as i32);
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Build_Target_8(mut kind: i32, mut value: i32) -> u16 {
    return ((((kind as u32) << (12)) | ((value as u32) & (4095_u32))) as u16);
}
pub unsafe fn Target_Kind_9(mut a: u16) -> i32 {
    return (((a as i32) >> (12)) & (15));
}
pub unsafe fn Target_Value_10(mut a: u16) -> i32 {
    return ((a as i32) & (4095));
}
pub unsafe fn Is_Target_Cell_11(mut a: u16) -> bool {
    return ((unsafe { Target_Kind_9(a) }) == (KindType_KIND_CELL as i32));
}
pub unsafe fn Is_Target_Animation_12(mut a: u16) -> bool {
    return ((unsafe { Target_Kind_9(a) }) == (KindType_KIND_ANIMATION as i32));
}
pub unsafe fn Is_Target_Object_13(mut a: u16) -> bool {
    return (((a as i32) != ((0_u16) as i32))
        && ((unsafe { Target_Kind_9(a) }) != (KindType_KIND_CELL as i32)));
}
pub type anon_14 = u32;
pub const anon_14_DIR_MIN: anon_14 = 0;
pub const anon_14_DIR_N: anon_14 = 0;
pub const anon_14_DIR_NE: anon_14 = 32;
pub const anon_14_DIR_E: anon_14 = 64;
pub const anon_14_DIR_SE: anon_14 = 96;
pub const anon_14_DIR_S: anon_14 = 128;
pub const anon_14_DIR_SW: anon_14 = 160;
pub const anon_14_DIR_W: anon_14 = 192;
pub const anon_14_DIR_NW: anon_14 = 224;
pub const anon_14_DIR_MAX: anon_14 = 255;
pub unsafe fn min_15(mut value1: i32, mut value2: i32) -> i32 {
    if ((value1) < (value2)) {
        return (value1);
    }
    return (value2);
}
pub unsafe fn max_16(mut value1: i32, mut value2: i32) -> i32 {
    if ((value1) > (value2)) {
        return (value1);
    }
    return (value2);
}
pub unsafe fn stricmp_17(mut a: *const libc::c_char, mut b: *const libc::c_char) -> i32 {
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
pub unsafe fn Coord_X_18(mut coord: u32) -> u16 {
    return (((coord) & (65535_u32)) as u16);
}
pub unsafe fn Coord_Y_19(mut coord: u32) -> u16 {
    return (((coord) >> (16)) as u16);
}
pub unsafe fn Cell_X_20(mut cell: i16) -> i32 {
    return ((((cell as u16) as u32) & (63_u32)) as i32);
}
pub unsafe fn Cell_Y_21(mut cell: i16) -> i32 {
    return (((((cell as u16) as u32) >> (6)) & (63_u32)) as i32);
}
pub unsafe fn XY_Coord_22(mut x: u16, mut y: u16) -> u32 {
    return ((x as u32) | ((y as u32) << (16)));
}
pub unsafe fn Pixel_To_Lepton_23(mut pixel: i32) -> u16 {
    return (((pixel) * ((256) / (24))) as u16);
}
pub unsafe fn XYP_COORD_24(mut x: i32, mut y: i32) -> u32 {
    return (unsafe {
        XY_Coord_22(
            ((((x) * (256)) / (24)) as u16),
            ((((y) * (256)) / (24)) as u16),
        )
    });
}
pub unsafe fn XYPixel_Coord_25(mut x: i32, mut y: i32) -> u32 {
    return (unsafe {
        XY_Coord_22(
            ((((x) * (256)) / (24)) as u16),
            ((((y) * (256)) / (24)) as u16),
        )
    });
}
pub unsafe fn XY_Cell_26(mut x: i32, mut y: i32) -> i16 {
    return ((((x as u32) & (63_u32)) | (((y as u32) & (63_u32)) << (6))) as i16);
}
pub unsafe fn Cell_Coord_27(mut cell: i16) -> u32 {
    let mut cx: u32 = ((unsafe { Cell_X_20(cell) }) as u32);
    let mut cy: u32 = ((unsafe { Cell_Y_21(cell) }) as u32);
    return ((((cx) << (8)) | (((256) / (2)) as u32))
        | ((((cy) << (8)) | (((256) / (2)) as u32)) << (16)));
}
pub unsafe fn Lepton_To_Pixel_28(mut lepton: u16) -> i32 {
    return ((((((lepton as i16) as i32) * (24)) + ((256) / (2)))
        - (if ((lepton as i32) < (0)) {
            ((256) - (1))
        } else {
            0
        }))
        / (256));
}
pub unsafe fn Coord_Snap_29(mut coord: u32) -> u32 {
    return (((coord) & (4278255360_u32))
        | ((((256) / (2)) as u32) | ((((256) / (2)) as u32) << (16))));
}
pub unsafe fn Coord_Fraction_30(mut coord: u32) -> u32 {
    return ((coord) & (16711935_u32));
}
pub unsafe fn Coord_Add_31(mut coord1: u32, mut coord2: u32) -> u32 {
    let mut x: u32 = ((((((unsafe { Coord_X_18(coord1) }) as i16) as i32)
        + (((unsafe { Coord_X_18(coord2) }) as i16) as i32)) as u16) as u32);
    let mut y: u32 = ((((((unsafe { Coord_Y_19(coord1) }) as i16) as i32)
        + (((unsafe { Coord_Y_19(coord2) }) as i16) as i32)) as u16) as u32);
    return (((x) | ((y) << (16))) as u32);
}
pub unsafe fn Coord_Sub_32(mut coord1: u32, mut coord2: u32) -> u32 {
    let mut x: u32 = ((((((unsafe { Coord_X_18(coord1) }) as i16) as i32)
        - (((unsafe { Coord_X_18(coord2) }) as i16) as i32)) as u16) as u32);
    let mut y: u32 = ((((((unsafe { Coord_Y_19(coord1) }) as i16) as i32)
        - (((unsafe { Coord_Y_19(coord2) }) as i16) as i32)) as u16) as u32);
    return (((x) | ((y) << (16))) as u32);
}
pub static mut Facing32Table_33: std::cell::LazyCell<[u8; 256]> =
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
pub unsafe fn Dir_To_32_34(mut facing: u8) -> i32 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Facing32Table_33))[(facing) as usize]
        as i32);
}
pub unsafe fn Dir_Facing_35(mut dir: u8) -> i32 {
    return (((dir as i32) >> (5)) & (7));
}
pub unsafe fn Desired_Facing8_36(mut x1: i32, mut y1: i32, mut x2: i32, mut y2: i32) -> u8 {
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
pub unsafe fn Desired_Facing256_37(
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
pub unsafe fn Direction256_38(mut coord1: u32, mut coord2: u32) -> u8 {
    return (unsafe {
        let _srcx: i32 = ((unsafe { Coord_X_18(coord1) }) as i32);
        let _srcy: i32 = ((unsafe { Coord_Y_19(coord1) }) as i32);
        let _dstx: i32 = ((unsafe { Coord_X_18(coord2) }) as i32);
        let _dsty: i32 = ((unsafe { Coord_Y_19(coord2) }) as i32);
        Desired_Facing256_37(_srcx, _srcy, _dstx, _dsty)
    });
}
pub unsafe fn Direction_39(mut coord1: u32, mut coord2: u32) -> u8 {
    return (unsafe {
        let _srcx: i32 = ((unsafe { Coord_X_18(coord1) }) as i32);
        let _srcy: i32 = ((unsafe { Coord_Y_19(coord1) }) as i32);
        let _dstx: i32 = ((unsafe { Coord_X_18(coord2) }) as i32);
        let _dsty: i32 = ((unsafe { Coord_Y_19(coord2) }) as i32);
        Desired_Facing256_37(_srcx, _srcy, _dstx, _dsty)
    });
}
pub unsafe fn Direction_40(mut cell1: i16, mut cell2: i16) -> u8 {
    return (unsafe {
        let _x1: i32 = (unsafe { Cell_X_20(cell1) });
        let _y1: i32 = (unsafe { Cell_Y_21(cell1) });
        let _x2: i32 = (unsafe { Cell_X_20(cell2) });
        let _y2: i32 = (unsafe { Cell_Y_21(cell2) });
        Desired_Facing8_36(_x1, _y1, _x2, _y2)
    });
}
pub unsafe fn Coord_Cell_41(mut coord: u32) -> i16 {
    let mut cx: u32 = (((coord) >> (8)) & (255_u32));
    let mut cy: u32 = (((coord) >> (24)) & (255_u32));
    return ((((cx) & (63_u32)) | (((cy) & (63_u32)) << (6))) as i16);
}
pub unsafe fn Distance_42(mut coord1: u32, mut coord2: u32) -> i32 {
    let mut diff1: i32 = 0_i32;
    let mut diff2: i32 = 0_i32;
    diff1 = (((unsafe { Coord_Y_19(coord1) }) as i32) - ((unsafe { Coord_Y_19(coord2) }) as i32));
    if ((diff1) < (0)) {
        diff1 = -diff1;
    }
    diff2 = (((unsafe { Coord_X_18(coord1) }) as i32) - ((unsafe { Coord_X_18(coord2) }) as i32));
    if ((diff2) < (0)) {
        diff2 = -diff2;
    }
    if ((diff1) > (diff2)) {
        return (((diff1 as u32).wrapping_add(((diff2 as u32).wrapping_div(2_u32)))) as i32);
    }
    return (((diff2 as u32).wrapping_add(((diff1 as u32).wrapping_div(2_u32)))) as i32);
}
pub unsafe fn Random_Pick_44(mut low: i32, mut high: i32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RandomPickCalls_43)).postfix_inc();
    return (low);
}
pub unsafe fn Random_Pick_45(mut low: SmudgeType, mut high: SmudgeType) -> SmudgeType {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RandomPickCalls_43)).postfix_inc();
    return (low);
}
pub unsafe fn calcx_46(mut param1: i16, mut distance: i16) -> i32 {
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
pub unsafe fn calcy_47(mut param1: i16, mut distance: i16) -> i32 {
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
pub unsafe fn Move_Point_48(x: *mut i16, y: *mut i16, mut dir: u8, mut distance: u16) {
    distance = distance;
    {
        let __tmp_0 = (unsafe {
            calcx_46(
                ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _cos_table_51))
                    .offset((dir) as isize)) as i16),
                (distance as i16),
            )
        });
        (*x) = (((*x) as i32) + __tmp_0) as i16
    };
    {
        let __tmp_1 = (unsafe {
            calcy_47(
                ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _sin_table_52))
                    .offset((dir) as isize)) as i16),
                (distance as i16),
            )
        });
        (*y) = (((*y) as i32) + __tmp_1) as i16
    };
}
static mut CosTable_49: std::cell::LazyCell<[u8; 256]> = std::cell::LazyCell::new(|| unsafe {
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
static mut SinTable_50: std::cell::LazyCell<[u8; 256]> = std::cell::LazyCell::new(|| unsafe {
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
static mut _cos_table_51: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe {
        ((&(*std::cell::LazyCell::force_mut(&mut *&raw mut CosTable_49))[(0) as usize] as *const u8)
            as *const u8 as *mut libc::c_char)
            .cast_const()
    });
static mut _sin_table_52: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe {
        ((&(*std::cell::LazyCell::force_mut(&mut *&raw mut SinTable_50))[(0) as usize] as *const u8)
            as *const u8 as *mut libc::c_char)
            .cast_const()
    });
pub unsafe fn Coord_Move_53(mut start: u32, mut dir: u8, mut distance: u16) -> u32 {
    (unsafe {
        let _x: *mut i16 = &mut (*((&mut start as *mut u32) as *mut i16));
        let _y: *mut i16 = &mut (*(((&mut start as *mut u32) as *mut i16).offset((1) as isize)));
        Move_Point_48(_x, _y, dir, distance)
    });
    return (start);
}
pub unsafe fn Coord_Scatter_54(mut coord: u32, mut distance: u32, mut lock: bool) -> u32 {
    let mut newcoord: u32 = 0_u32;
    newcoord = (unsafe {
        Coord_Move_53(
            coord,
            ((unsafe { Random_Pick_44((anon_14_DIR_N as i32), (anon_14_DIR_MAX as i32)) }) as u8),
            (distance as u16),
        )
    });
    if (((newcoord) & (2147516416_u32)) != 0) {
        newcoord = coord;
    }
    if lock {
        newcoord = (unsafe { Coord_Snap_29(newcoord) });
    }
    return (newcoord);
}
pub unsafe fn Coord_XLepton_55(mut coord: u32) -> u16 {
    return (((coord) & (255_u32)) as u16);
}
pub unsafe fn Coord_YLepton_56(mut coord: u32) -> u16 {
    return ((((coord) >> (16)) & (255_u32)) as u16);
}
pub static mut Pixel2Lepton_57: std::cell::LazyCell<[u8; 24]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            0_u8, 11_u8, 21_u8, 32_u8, 43_u8, 53_u8, 64_u8, 75_u8, 85_u8, 96_u8, 107_u8, 117_u8,
            128_u8, 139_u8, 149_u8, 160_u8, 171_u8, 181_u8, 192_u8, 203_u8, 213_u8, 224_u8, 235_u8,
            245_u8,
        ]
    });
pub unsafe fn Coord_Spillage_List_58(mut coord: u32, mut maxsize: i32) -> *const i16 {
    let mut index: i32 = 0;
    let mut x: i32 = 0_i32;
    let mut y: i32 = 0_i32;
    if ((maxsize) > ((24) * (2))) {
        return (&(*std::cell::LazyCell::force_mut(&mut *&raw mut _gigundo_62))[(0) as usize]
            as *const i16);
    }
    if ((maxsize) > (24)) {
        maxsize = ((unsafe { min_15(maxsize, ((24) * (2))) }) / (2));
        x = (((24) * ((unsafe { Coord_XLepton_55(coord) }) as i32)) / (256));
        y = (((24) * ((unsafe { Coord_YLepton_56(coord) }) as i32)) / (256));
        let mut left: i32 = ((x) - (maxsize));
        let mut right: i32 = ((x) + (maxsize));
        let mut top: i32 = ((y) - (maxsize));
        let mut bottom: i32 = ((y) + (maxsize));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_60))
            [(index.postfix_inc()) as usize] = 0_i16;
        if ((left) < (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_60))
                [(index.postfix_inc()) as usize] = (-1_i32 as i16);
        }
        if ((right) >= (24)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_60))
                [(index.postfix_inc()) as usize] = 1_i16;
        }
        if ((top) < (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_60))
                [(index.postfix_inc()) as usize] = (-64_i32 as i16);
        }
        if ((bottom) >= (24)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_60))
                [(index.postfix_inc()) as usize] = 64_i16;
        }
        if ((left) < (0)) && ((top) < (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_60))
                [(index.postfix_inc()) as usize] = (-((64) + (1)) as i16);
        }
        if ((right) >= (24)) && ((bottom) >= (24)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_60))
                [(index.postfix_inc()) as usize] = (((64) + (1)) as i16);
        }
        if ((left) < (0)) && ((bottom) >= (24)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_60))
                [(index.postfix_inc()) as usize] = (((64) - (1)) as i16);
        }
        if ((right) >= (24)) && ((top) < (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_60))
                [(index.postfix_inc()) as usize] = (-((64) - (1)) as i16);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_60))[(index) as usize] = 32767_i16;
        return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut _manual_60))[(0) as usize]
            as *mut i16)
            .cast_const();
    }
    let mut posval: i32 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Pixel2Lepton_57))
        [(((24) - (maxsize)) / (2)) as usize] as i32);
    x = (((unsafe { Coord_XLepton_55(coord) }) as i32) - (128));
    y = (((unsafe { Coord_YLepton_56(coord) }) as i32) - (128));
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
    return (&(*std::cell::LazyCell::force_mut(&mut *&raw mut _MoveSpillage_59))
        [((*std::cell::LazyCell::force_mut(&mut *&raw mut _SpillTable_61))[(index) as usize])
            as usize][(0) as usize] as *const i16);
}
static mut _MoveSpillage_59: std::cell::LazyCell<[[i16; 5]; 9]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            [0_i16, (-64_i32 as i16), 32767_i16, 0_i16, 0_i16],
            [
                0_i16,
                (-64_i32 as i16),
                1_i16,
                (-((64) - (1)) as i16),
                32767_i16,
            ],
            [0_i16, 1_i16, 32767_i16, 0_i16, 0_i16],
            [0_i16, 1_i16, 64_i16, (((64) + (1)) as i16), 32767_i16],
            [0_i16, 64_i16, 32767_i16, 0_i16, 0_i16],
            [
                0_i16,
                (-1_i32 as i16),
                64_i16,
                (((64) - (1)) as i16),
                32767_i16,
            ],
            [0_i16, (-1_i32 as i16), 32767_i16, 0_i16, 0_i16],
            [
                0_i16,
                (-1_i32 as i16),
                (-64_i32 as i16),
                (-((64) + (1)) as i16),
                32767_i16,
            ],
            [0_i16, 32767_i16, 0_i16, 0_i16, 0_i16],
        ]
    });
static mut _manual_60: std::cell::LazyCell<[i16; 10]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16; 10] });
static mut _SpillTable_61: std::cell::LazyCell<[i8; 16]> = std::cell::LazyCell::new(|| unsafe {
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
static mut _gigundo_62: std::cell::LazyCell<[i16; 26]> = std::cell::LazyCell::new(|| unsafe {
    [
        (-(((2) * (64)) - (2)) as i16),
        (-(((2) * (64)) - (1)) as i16),
        (-((2) * (64)) as i16),
        (-(((2) * (64)) + (1)) as i16),
        (-(((2) * (64)) + (2)) as i16),
        (-(((1) * (64)) - (2)) as i16),
        (-(((1) * (64)) - (1)) as i16),
        (-((1) * (64)) as i16),
        (-(((1) * (64)) + (1)) as i16),
        (-(((1) * (64)) + (2)) as i16),
        (-(((0) * (64)) - (2)) as i16),
        (-(((0) * (64)) - (1)) as i16),
        (-((0) * (64)) as i16),
        (-(((0) * (64)) + (1)) as i16),
        (-(((0) * (64)) + (2)) as i16),
        ((((1) * (64)) - (2)) as i16),
        ((((1) * (64)) - (1)) as i16),
        (((1) * (64)) as i16),
        ((((1) * (64)) + (1)) as i16),
        ((((1) * (64)) + (2)) as i16),
        ((((2) * (64)) - (2)) as i16),
        ((((2) * (64)) - (1)) as i16),
        (((2) * (64)) as i16),
        ((((2) * (64)) + (1)) as i16),
        ((((2) * (64)) + (2)) as i16),
        32767_i16,
    ]
});
pub unsafe fn Distance_67(mut target1: u16, mut target2: u16) -> i32 {
    return (unsafe {
        let _coord1: u32 = (unsafe { As_Coord_68(target1) });
        let _coord2: u32 = (unsafe { As_Coord_68(target2) });
        Distance_42(_coord1, _coord2)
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
    pub Type: AnimType,
    pub Size: i32,
    pub Biggest: i32,
    pub Damage: u32,
    pub Delay: u8,
    pub Start: i32,
    pub LoopStart: i32,
    pub LoopEnd: i32,
    pub Stages: i32,
    pub Loops: libc::c_char,
    pub Sound: VocType,
    pub ChainTo: AnimType,
    pub VirtualStages: i32,
    pub VirtualScale: i32,
    pub VirtualAnim: AnimType,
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
        (&raw mut (*this).Type).write(AnimType_ANIM_NONE);
        (&raw mut (*this).Size).write(0);
        (&raw mut (*this).Biggest).write(0);
        (&raw mut (*this).Damage).write(0_u32);
        (&raw mut (*this).Delay).write(0_u8);
        (&raw mut (*this).Start).write(0);
        (&raw mut (*this).LoopStart).write(0);
        (&raw mut (*this).LoopEnd).write(0);
        (&raw mut (*this).Stages).write(0);
        (&raw mut (*this).Loops).write((1 as libc::c_char));
        (&raw mut (*this).Sound).write(VocType_VOC_NONE);
        (&raw mut (*this).ChainTo).write(AnimType_ANIM_NONE);
        (&raw mut (*this).VirtualStages).write(-1_i32);
        (&raw mut (*this).VirtualScale).write(256);
        (&raw mut (*this).VirtualAnim).write(AnimType_ANIM_NONE);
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
    pub unsafe fn Remap_Table(
        this: *const Self,
        mut forced: bool,
        mut shade: bool,
    ) -> *const ::libc::c_void {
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CellClass {
    pub BuildingHere: bool,
    pub TerrainVal: *const ::libc::c_void,
    pub UnitFixture: *mut UnitClass,
    pub ThreatAdjustCalls: i32,
    pub LastThreat: i32,
    pub LastThreatHouse: HousesType,
    pub TiberiumLevel: i32,
    pub ReduceTiberiumCalls: i32,
}
impl CellClass {
    pub unsafe fn Cell_Building(this: *const Self) -> bool {
        return ((*this).BuildingHere);
    }
    pub unsafe fn Cell_Terrain(this: *const Self) -> *const ::libc::c_void {
        return ((*this).TerrainVal);
    }
    pub unsafe fn Cell_Unit(this: *const Self) -> *mut UnitClass {
        return ((*this).UnitFixture);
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
        (&raw mut (*this).BuildingHere).write(false);
        (&raw mut (*this).TerrainVal).write(std::ptr::null());
        (&raw mut (*this).UnitFixture).write(std::ptr::null_mut());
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
pub struct MapClass {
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
    pub SightCalls: i32,
    pub LastSightCell: i16,
    pub LastSightRange: i32,
    pub LastSightHouse: *mut HouseClass,
    pub LastSightIncremental: bool,
    pub ClosestResult: u32,
    pub ClosestCalls: i32,
    pub InRadarVal: bool,
    pub OverlapUpCalls: i32,
    pub OverlapDownCalls: i32,
    pub UnitShadow: *const ::libc::c_void,
    pub WhiteTranslucentTable: *const ::libc::c_void,
    pub TranslucentTable: *const ::libc::c_void,
    pub RemapTables: [[*const ::libc::c_void; 4]; 10],
}
impl MapClass {
    pub unsafe fn operator_index_2(this: *mut Self, mut coord: u32) -> *mut CellClass {
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubMapCells_69))
            [((((unsafe { Coord_Cell_41(coord) }) as u16) as i32) & (16383)) as usize]);
    }
    pub unsafe fn operator_index_3(this: *const Self, mut coord: u32) -> *const CellClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut StubMapCells_69))
            [((((unsafe { Coord_Cell_41(coord) }) as u16) as i32) & (16383)) as usize]);
    }
    pub unsafe fn operator_index_4(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubMapCells_69))
            [(((cell as u16) as i32) & (16383)) as usize]);
    }
    pub unsafe fn operator_index_5(this: *const Self, mut cell: i16) -> *const CellClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut StubMapCells_69))
            [(((cell as u16) as i32) & (16383)) as usize]);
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
    pub unsafe fn Sight_From(
        this: *mut Self,
        mut house: *mut HouseClass,
        mut cell: i16,
        mut sightrange: i32,
        mut incremental: bool,
    ) {
        (*this).SightCalls.postfix_inc();
        (*this).LastSightCell = cell;
        (*this).LastSightRange = sightrange;
        (*this).LastSightHouse = house;
        (*this).LastSightIncremental = incremental;
    }
    pub unsafe fn In_Radar(this: *const Self, mut cell: i16) -> bool {
        return ((*this).InRadarVal);
    }
    pub unsafe fn Closest_Free_Spot(this: *const Self, mut coord: u32, mut any: bool) -> u32 {
        (*(this as *mut MapClass)).ClosestCalls.postfix_inc();
        return ((*(this as *mut MapClass)).ClosestResult);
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
        (&raw mut (*this).SightCalls).write(0);
        (&raw mut (*this).LastSightCell).write(0_i16);
        (&raw mut (*this).LastSightRange).write(0);
        (&raw mut (*this).LastSightHouse).write(std::ptr::null_mut());
        (&raw mut (*this).LastSightIncremental).write(false);
        (&raw mut (*this).ClosestResult).write(0_u32);
        (&raw mut (*this).ClosestCalls).write(0);
        (&raw mut (*this).InRadarVal).write(true);
        (&raw mut (*this).OverlapUpCalls).write(0);
        (&raw mut (*this).OverlapDownCalls).write(0);
        (&raw mut (*this).UnitShadow).write(std::ptr::null());
        (&raw mut (*this).WhiteTranslucentTable).write(std::ptr::null());
        (&raw mut (*this).TranslucentTable).write(std::ptr::null());
        (&raw mut (*this).RemapTables)
            .write(std::array::from_fn::<_, 10, _>(|_| Default::default()));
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
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub SaveLoadPadding: [u8; 8],
}
impl AbstractClass {
    pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        (&raw mut (*this).RTTI).write(rtti);
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).Coord).write(4294967295_u32);
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).IsRecentlyCreated).write(0_u32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
        {
            let mut __tmp_2 = { ((*this).SaveLoadPadding.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_2 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 8]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_2
        };
    }
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).ID).write(0);
        (&raw mut (*this).Coord).write(0_u32);
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).IsRecentlyCreated).write(0_u32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
        {
            let mut __tmp_3 = { ((*this).SaveLoadPadding.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_3 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 8]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_3
        };
    }
    pub unsafe fn Owner(this: *const Self) -> HousesType {
        return HousesType_HOUSE_NONE;
    }
    pub unsafe fn As_Target(this: *const Self) -> u16 {
        return (unsafe {
            let _kind: i32 = (unsafe { CNC_KindOf_7((*this).RTTI) });
            let _value: i32 = (*this).ID;
            Build_Target_8(_kind, _value)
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
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).IsRecentlyCreated).write(0_u32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
        {
            let mut __tmp_4 = { ((*this).SaveLoadPadding.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_4 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 8]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_4
        };
    }
}
impl DestructibleUnsafe for AbstractClass {
    unsafe fn destroy(this: *mut Self) {}
}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, CopyableUnsafe)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct ObjectClass {
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask: u16,
    pub IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Strength: i16,
    pub SaveLoadPadding: [u8; 16],
    pub StubTypeObj: ObjectTypeClass,
    pub EnterCellResult: MoveType,
    pub DamageResult: ResultType,
    pub LayerVal: LayerType,
    pub MarkCalls: i32,
    pub MarkForRedrawCalls: i32,
    pub LimboCalls: i32,
    pub UnlimboCalls: i32,
    pub DetachAllCalls: i32,
    pub UnselectAllCalls: i32,
    pub HiddenCalls: i32,
    pub FireOutCalls: i32,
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
        (&raw mut (*this).IsInLimbo).write(1_u32);
        (&raw mut (*this).IsSelected).write(0_u32);
        (&raw mut (*this).IsSelectedMask).write(0_u16);
        (&raw mut (*this).IsAnimAttached).write(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Strength).write(255_i16);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 16]);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).StubTypeObj);
        (&raw mut (*this).EnterCellResult).write(MoveType_MOVE_OK);
        (&raw mut (*this).DamageResult).write(ResultType_RESULT_NONE);
        (&raw mut (*this).LayerVal).write(LayerType_LAYER_GROUND);
        (&raw mut (*this).MarkCalls).write(0);
        (&raw mut (*this).MarkForRedrawCalls).write(0);
        (&raw mut (*this).LimboCalls).write(0);
        (&raw mut (*this).UnlimboCalls).write(0);
        (&raw mut (*this).DetachAllCalls).write(0);
        (&raw mut (*this).UnselectAllCalls).write(0);
        (&raw mut (*this).HiddenCalls).write(0);
        (&raw mut (*this).FireOutCalls).write(0);
        (&raw mut (*this).TakeDamageCalls).write(0);
        (&raw mut (*this).LastDamage).write(0);
        (&raw mut (*this).LastDamageWarhead).write(WarheadType_WARHEAD_NONE);
        (&raw mut (*this).LastDamageSource).write(std::ptr::null_mut());
        {
            let mut __tmp_5 = { ((*this).SaveLoadPadding.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_5 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 16]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_5
        };
    }
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).IsDown).write(0_u32);
        (&raw mut (*this).IsToDamage).write(0_u32);
        (&raw mut (*this).IsToDisplay).write(0_u32);
        (&raw mut (*this).IsInLimbo).write(0_u32);
        (&raw mut (*this).IsSelected).write(0_u32);
        (&raw mut (*this).IsSelectedMask).write(0_u16);
        (&raw mut (*this).IsAnimAttached).write(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Strength).write(0_i16);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 16]);
        ObjectTypeClass::construct_1(&raw mut (*this).StubTypeObj, x);
        (&raw mut (*this).EnterCellResult).write(MoveType_MOVE_OK);
        (&raw mut (*this).DamageResult).write(ResultType_RESULT_NONE);
        (&raw mut (*this).LayerVal).write(LayerType_LAYER_GROUND);
        (&raw mut (*this).MarkCalls).write(0);
        (&raw mut (*this).MarkForRedrawCalls).write(0);
        (&raw mut (*this).LimboCalls).write(0);
        (&raw mut (*this).UnlimboCalls).write(0);
        (&raw mut (*this).DetachAllCalls).write(0);
        (&raw mut (*this).UnselectAllCalls).write(0);
        (&raw mut (*this).HiddenCalls).write(0);
        (&raw mut (*this).FireOutCalls).write(0);
        (&raw mut (*this).TakeDamageCalls).write(0);
        (&raw mut (*this).LastDamage).write(0);
        (&raw mut (*this).LastDamageWarhead).write(WarheadType_WARHEAD_NONE);
        (&raw mut (*this).LastDamageSource).write(std::ptr::null_mut());
        {
            let mut __tmp_6 = { ((*this).SaveLoadPadding.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_6 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 16]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_6
        };
    }
    pub unsafe fn Is_Techno(this: *const Self) -> bool {
        return ((((((*this).RTTI as i32) == (RTTIType_RTTI_INFANTRY as i32))
            || (((*this).RTTI as i32) == (RTTIType_RTTI_UNIT as i32)))
            || (((*this).RTTI as i32) == (RTTIType_RTTI_AIRCRAFT as i32)))
            || (((*this).RTTI as i32) == (RTTIType_RTTI_BUILDING as i32)));
    }
    pub unsafe fn Class_Of(this: *const Self) -> *const ObjectTypeClass {
        return &((*this).StubTypeObj);
    }
    pub unsafe fn In_Which_Layer(this: *const Self) -> LayerType {
        return ((*this).LayerVal);
    }
    pub unsafe fn Target_Coord(this: *const Self) -> u32 {
        return (unsafe { ObjectClass::Center_Coord(this) });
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
    pub unsafe fn Can_Enter_Cell(this: *const Self, mut _a0: i16, mut _a1: i32) -> MoveType {
        return ((*this).EnterCellResult);
    }
    pub unsafe fn Mark_For_Redraw(this: *mut Self) {
        (*this).MarkForRedrawCalls.postfix_inc();
        (*this).IsToDisplay = (true as u32);
    }
    pub unsafe fn Unselect_All_Players(this: *mut Self) {
        (*this).UnselectAllCalls.postfix_inc();
        (*this).IsSelected = (false as u32);
        (*this).IsSelectedMask = 0_u16;
    }
    pub unsafe fn Detach_All(this: *mut Self, mut all: bool) {
        (*this).DetachAllCalls.postfix_inc();
    }
    pub unsafe fn Hidden(this: *mut Self) {
        (*this).HiddenCalls.postfix_inc();
    }
    pub unsafe fn Fire_Out(this: *mut Self) {
        (*this).FireOutCalls.postfix_inc();
    }
    pub unsafe fn Take_Damage(
        this: *mut Self,
        mut damage: i32,
        mut distance: i32,
        mut warhead: WarheadType,
        mut source: *mut TechnoClass,
    ) -> ResultType {
        (*this).TakeDamageCalls.postfix_inc();
        (*this).LastDamage = damage;
        (*this).LastDamageWarhead = warhead;
        (*this).LastDamageSource = source;
        (*this).Strength = ((((*this).Strength as i32) - (damage)) as i16);
        return ((*this).DamageResult);
    }
    pub unsafe fn Limbo(this: *mut Self) -> bool {
        (*this).LimboCalls.postfix_inc();
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_64))
            && (!((*this).IsInLimbo != 0))
        {
            (unsafe { ObjectClass::Unselect_All_Players(this) });
            (unsafe { ObjectClass::Detach_All(this, true) });
            (unsafe { ObjectClass::Mark(this, MarkType_MARK_UP) });
            (unsafe {
                let _object: *const ObjectClass = (this).cast_const();
                let _layer: LayerType =
                    (unsafe { ObjectClass::In_Which_Layer((this).cast_const()) });
                MapClass::Remove(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_70)),
                    _object,
                    _layer,
                )
            });
            if ((*(unsafe { ObjectClass::Class_Of((this).cast_const()) })).IsSentient != 0) {
                (unsafe {
                    LogicStub::Delete(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_71)),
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
    pub unsafe fn Unlimbo(this: *mut Self, mut coord: u32) -> bool {
        (*this).UnlimboCalls.postfix_inc();
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_64))
            && ((*this).IsInLimbo != 0))
            && (!((*this).IsDown != 0))
        {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_65)) != 0)
                || (((unsafe {
                    ObjectClass::Can_Enter_Cell(
                        (this).cast_const(),
                        (unsafe { Coord_Cell_41(coord) }),
                        0,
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
                                MapClass::Submit(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_70,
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
                                        &mut *&raw mut Logic_71,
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
    pub unsafe fn Draw_It(this: *mut Self, mut x: i32, mut y: i32, mut window: WindowNumberType) {}
    pub unsafe fn Render(this: *mut Self, mut forced: bool) -> bool {
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        let mut coord: u32 = (unsafe { ObjectClass::Render_Coord((this).cast_const()) });
        if (((forced) || ((*this).IsToDisplay != 0)) && ((*this).IsDown != 0))
            && (!((*this).IsInLimbo != 0))
        {
            (*this).IsToDisplay = (false as u32);
            if (unsafe {
                MapClass::Coord_To_Pixel(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_70)),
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
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsDown).write(0_u32);
        (&raw mut (*this).IsToDamage).write(0_u32);
        (&raw mut (*this).IsToDisplay).write(0_u32);
        (&raw mut (*this).IsInLimbo).write(1_u32);
        (&raw mut (*this).IsSelected).write(0_u32);
        (&raw mut (*this).IsSelectedMask).write(0_u16);
        (&raw mut (*this).IsAnimAttached).write(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Strength).write(255_i16);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 16]);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).StubTypeObj);
        (&raw mut (*this).EnterCellResult).write(MoveType_MOVE_OK);
        (&raw mut (*this).DamageResult).write(ResultType_RESULT_NONE);
        (&raw mut (*this).LayerVal).write(LayerType_LAYER_GROUND);
        (&raw mut (*this).MarkCalls).write(0);
        (&raw mut (*this).MarkForRedrawCalls).write(0);
        (&raw mut (*this).LimboCalls).write(0);
        (&raw mut (*this).UnlimboCalls).write(0);
        (&raw mut (*this).DetachAllCalls).write(0);
        (&raw mut (*this).UnselectAllCalls).write(0);
        (&raw mut (*this).HiddenCalls).write(0);
        (&raw mut (*this).FireOutCalls).write(0);
        (&raw mut (*this).TakeDamageCalls).write(0);
        (&raw mut (*this).LastDamage).write(0);
        (&raw mut (*this).LastDamageWarhead).write(WarheadType_WARHEAD_NONE);
        (&raw mut (*this).LastDamageSource).write(std::ptr::null_mut());
        (*this).Coord = 4294967295_u32;
        {
            let mut __tmp_7 = { ((*this).SaveLoadPadding.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_7 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 16]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_7
        };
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
    pub RiskValue: i32,
}
impl TechnoClass {
    pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).RiskValue).write(0);
    }
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).RiskValue).write(0);
    }
    pub unsafe fn Is_Techno(this: *const Self) -> bool {
        return (true);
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
    pub unsafe fn Owner(this: *const Self) -> HousesType {
        if (unsafe { ObjectClass::Is_Techno(this) }) {
            let mut tech: *const TechnoClass = (this as *const TechnoClass);
            return (unsafe { TechnoClass::Owner(&raw const (*tech)) });
        }
        return (HousesType_HOUSE_NONE);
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
                    if ((*(unsafe { ObjectClass::Class_Of((this).cast_const()) })).IsFootprint != 0)
                    {
                        (unsafe {
                            let _cell: i16 = (unsafe { Coord_Cell_41((*this).Coord) });
                            let _object: *mut ObjectClass = this;
                            MapClass::Overlap_Up(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_70)),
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
                            let _cell: i16 = (unsafe { Coord_Cell_41((*this).Coord) });
                            let _object: *mut ObjectClass = this;
                            MapClass::Overlap_Down(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_70)),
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
                cell = (unsafe { Coord_Cell_41((*this).Coord) });
            } else {
                tech = std::ptr::null_mut();
            }
            if ((mark as i32) == (MarkType_MARK_DOWN as i32)) && (!((*this).IsDown != 0)) {
                if ((!(tech).is_null())
                    && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_1)).Type as i32)
                        == (GameEnum_GAME_NORMAL as i32)))
                    && (((unsafe { ObjectClass::In_Which_Layer((this).cast_const()) }) as i32)
                        == (LayerType_LAYER_GROUND as i32))
                {
                    (unsafe {
                        CellClass::Adjust_Threat(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_4(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_70,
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
                    && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_1)).Type as i32)
                        == (GameEnum_GAME_NORMAL as i32)))
                    && (((unsafe { ObjectClass::In_Which_Layer((this).cast_const()) }) as i32)
                        == (LayerType_LAYER_GROUND as i32))
                {
                    (unsafe {
                        CellClass::Adjust_Threat(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_4(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_70,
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
                        let _cell: i16 = (unsafe { Coord_Cell_41((*this).Coord) });
                        let _object: *mut ObjectClass = this;
                        MapClass::Overlap_Up(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_70)),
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
pub type StructType = libc::c_char;
pub const StructType_STRUCT_NONE: StructType = -1;
pub const StructType_STRUCT_WEAP: StructType = 0;
pub const StructType_STRUCT_GTOWER: StructType = 1;
pub const StructType_STRUCT_ATOWER: StructType = 2;
pub const StructType_STRUCT_OBELISK: StructType = 3;
pub const StructType_STRUCT_RADAR: StructType = 4;
pub const StructType_STRUCT_TURRET: StructType = 5;
pub const StructType_STRUCT_CONST: StructType = 6;
pub const StructType_STRUCT_REFINERY: StructType = 7;
pub const StructType_STRUCT_STORAGE: StructType = 8;
pub const StructType_STRUCT_HELIPAD: StructType = 9;
pub const StructType_STRUCT_SAM: StructType = 10;
pub const StructType_STRUCT_AIRSTRIP: StructType = 11;
pub const StructType_STRUCT_POWER: StructType = 12;
pub const StructType_STRUCT_ADVANCED_POWER: StructType = 13;
pub const StructType_STRUCT_HOSPITAL: StructType = 14;
pub const StructType_STRUCT_BARRACKS: StructType = 15;
pub const StructType_STRUCT_TANKER: StructType = 16;
pub const StructType_STRUCT_REPAIR: StructType = 17;
pub const StructType_STRUCT_BIO_LAB: StructType = 18;
pub const StructType_STRUCT_HAND: StructType = 19;
pub const StructType_STRUCT_TEMPLE: StructType = 20;
pub const StructType_STRUCT_EYE: StructType = 21;
pub const StructType_STRUCT_MISSION: StructType = 22;
pub const StructType_STRUCT_COUNT: StructType = 23;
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
    pub Type: StructType,
}
impl BuildingClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Type).write(StructType_STRUCT_NONE);
    }
    pub unsafe fn operator_eq(this: *const Self, mut t: StructType) -> bool {
        return (((*this).Type as i32) == (t as i32));
    }
    pub unsafe fn operator_ne(this: *const Self, mut t: StructType) -> bool {
        return (((*this).Type as i32) != (t as i32));
    }
}
impl DefaultConstructibleUnsafe for BuildingClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(StructType_STRUCT_NONE);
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
pub type UnitType = libc::c_char;
pub const UnitType_UNIT_NONE: UnitType = -1;
pub const UnitType_UNIT_HTANK: UnitType = 0;
pub const UnitType_UNIT_MTANK: UnitType = 1;
pub const UnitType_UNIT_LTANK: UnitType = 2;
pub const UnitType_UNIT_STANK: UnitType = 3;
pub const UnitType_UNIT_FTANK: UnitType = 4;
pub const UnitType_UNIT_VICE: UnitType = 5;
pub const UnitType_UNIT_APC: UnitType = 6;
pub const UnitType_UNIT_MLRS: UnitType = 7;
pub const UnitType_UNIT_JEEP: UnitType = 8;
pub const UnitType_UNIT_BUGGY: UnitType = 9;
pub const UnitType_UNIT_HARVESTER: UnitType = 10;
pub const UnitType_UNIT_ARTY: UnitType = 11;
pub const UnitType_UNIT_MSAM: UnitType = 12;
pub const UnitType_UNIT_HOVER: UnitType = 13;
pub const UnitType_UNIT_MHQ: UnitType = 14;
pub const UnitType_UNIT_GUNBOAT: UnitType = 15;
pub const UnitType_UNIT_MCV: UnitType = 16;
pub const UnitType_UNIT_BIKE: UnitType = 17;
pub const UnitType_UNIT_TRIC: UnitType = 18;
pub const UnitType_UNIT_TREX: UnitType = 19;
pub const UnitType_UNIT_RAPT: UnitType = 20;
pub const UnitType_UNIT_STEG: UnitType = 21;
pub const UnitType_UNIT_COUNT: UnitType = 22;
pub const UnitType_UNIT_FIRST: UnitType = 0;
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
pub struct UnitClass {
    pub Type: UnitType,
}
impl UnitClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Type).write(UnitType_UNIT_NONE);
    }
    pub unsafe fn operator_eq(this: *const Self, mut t: UnitType) -> bool {
        return (((*this).Type as i32) == (t as i32));
    }
    pub unsafe fn operator_ne(this: *const Self, mut t: UnitType) -> bool {
        return (((*this).Type as i32) != (t as i32));
    }
}
impl DefaultConstructibleUnsafe for UnitClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(UnitType_UNIT_NONE);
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
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct StageClass {
    Stage: u16,
    StageTimer: u8,
    Rate: u8,
}
impl StageClass {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Stage).write(0_u16);
        (&raw mut (*this).StageTimer).write(0_u8);
        (&raw mut (*this).Rate).write(0_u8);
    }
    pub unsafe fn Fetch_Stage(this: *const Self) -> i32 {
        return (((*this).Stage) as i32);
    }
    pub unsafe fn Fetch_Rate(this: *const Self) -> i32 {
        return (((*this).Rate) as i32);
    }
    pub unsafe fn Set_Stage(this: *mut Self, mut stage: i32) {
        (*this).Stage = (stage as u16);
    }
    pub unsafe fn Set_Rate(this: *mut Self, mut rate: u8) {
        (*this).Rate = {
            (*this).StageTimer = rate;
            (*this).StageTimer
        };
    }
    pub unsafe fn AI(this: *mut Self) {}
    pub unsafe fn Graphic_Logic(this: *mut Self) -> bool {
        if ((*this).Rate != 0) {
            (*this).StageTimer.postfix_dec();
            if !((*this).StageTimer != 0) {
                (*this).Stage.postfix_inc();
                (*this).StageTimer = (*this).Rate;
                return (true);
            }
        }
        return (false);
    }
}
impl DefaultConstructibleUnsafe for StageClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Stage).write(0_u16);
        (&raw mut (*this).StageTimer).write(0_u8);
        (&raw mut (*this).Rate).write(0_u8);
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
                delay = (*std::cell::LazyCell::force_mut(&mut *&raw mut _adjust_99))
                    [((delay) - (1)) as usize]
                    [(*std::cell::LazyCell::force_mut(&mut *&raw mut GameSpeed_98)) as usize];
            } else {
                delay = (((delay) * (8))
                    / ((*std::cell::LazyCell::force_mut(&mut *&raw mut GameSpeed_98)) + (1)));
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
static mut _adjust_99: std::cell::LazyCell<[[i32; 8]; 4]> = std::cell::LazyCell::new(|| unsafe {
    [
        [2, 2, 1, 1, 1, 1, 1, 1],
        [3, 3, 3, 2, 2, 2, 1, 1],
        [5, 4, 4, 3, 3, 2, 2, 1],
        [7, 6, 5, 4, 4, 4, 3, 2],
    ]
});
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, CopyableUnsafe)]
#[cpp_into(AnimType, to_AnimType)]
pub struct AnimClass {
    pub Object: *mut ObjectClass,
    pub SortTarget: u16,
    pub OwnerHouse: HousesType,
    pub Loops: libc::c_char,
    IsToDelete: u32,
    IsBrandNew: u32,
    IsAlternate: u32,
    IsInvisible: u32,
    VisibleFlags: u32,
    Class: *const AnimTypeClass,
    Delay: u8,
    Accum: u8,
    VirtualAnim: *mut AnimClass,
    KillTime: u64,
    SaveLoadPadding: [u8; 24],
}
impl AnimClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut animnum: AnimType,
        mut coord: u32,
        mut timedelay: u8,
        mut loop_: libc::c_char,
        mut alt: bool,
    ) {
        (&raw mut (*this).Object).write(std::ptr::null_mut());
        (&raw mut (*this).SortTarget).write(0_u16);
        (&raw mut (*this).OwnerHouse).write((0 as libc::c_char));
        (&raw mut (*this).Loops).write((0 as libc::c_char));
        (&raw mut (*this).IsToDelete).write(0_u32);
        (&raw mut (*this).IsBrandNew).write(0_u32);
        (&raw mut (*this).IsAlternate).write(0_u32);
        (&raw mut (*this).IsInvisible).write(0_u32);
        (&raw mut (*this).VisibleFlags).write(0_u32);
        (&raw mut (*this).Class)
            .write((unsafe { AnimTypeClass::As_Reference(animnum) }).cast_const());
        (&raw mut (*this).Delay).write(0_u8);
        (&raw mut (*this).Accum).write(0_u8);
        (&raw mut (*this).VirtualAnim).write(std::ptr::null_mut());
        (&raw mut (*this).KillTime).write(0_u64);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 24]);
        (*this).Object = std::ptr::null_mut();
        (*this).SortTarget = (0_u16);
        (*this).OwnerHouse = HousesType_HOUSE_NONE;
        (*this).KillTime = 0_u64;
        if (((*(*this).Class).Stages) == (-1_i32)) {
            (*(&raw const (*(*this).Class).Stages).cast_mut()) = (unsafe {
                Get_Build_Frame_Count_102(
                    (unsafe { ObjectTypeClass::Get_Image_Data(&raw const (*(*this).Class)) }),
                )
            });
        }
        if (((*(*this).Class).LoopEnd) == (-1_i32)) {
            (*(&raw const (*(*this).Class).LoopEnd).cast_mut()) = (*(*this).Class).Stages;
        }
        if ((*(*this).Class).IsNormalized != 0) {
            (unsafe {
                let _rate: u8 = ((unsafe {
                    OptionsClass::Normalize_Delay(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_100)),
                        ((*(*this).Class).Delay as i32),
                    )
                }) as u8);
                StageClass::Set_Rate(this, _rate)
            });
        } else {
            (unsafe {
                let _rate: u8 = (*(*this).Class).Delay;
                StageClass::Set_Rate(this, _rate)
            });
        }
        (unsafe { StageClass::Set_Stage(this, 0) });
        (*this).Accum = 0_u8;
        coord = (unsafe { AnimClass::Adjust_Coord(this, coord) });
        (unsafe { ObjectClass::Unlimbo(this, coord) });
        (*this).VisibleFlags = (-1_i32 as u32);
        if (((unsafe { AnimClass::to_AnimType(&raw const (*this)) }) as i32)
            == (AnimType_ANIM_LZ_SMOKE as i32))
        {
            (unsafe {
                MapClass::Sight_From(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_70)),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_66)),
                    (unsafe { Coord_Cell_41(coord) }),
                    4,
                    false,
                )
            });
        }
        (*this).Delay = timedelay;
        if (((*(*this).Class).Loops as i32) >= (0)) {
            (*this).Loops = ((((if (((loop_) as i32) > ((1 as libc::c_char) as i32)) {
                (loop_)
            } else {
                (1 as libc::c_char)
            }) as i32)
                * ((*(*this).Class).Loops as i32)) as libc::c_char);
            (*this).Loops = (if ((((*this).Loops) as i32) > ((1 as libc::c_char) as i32)) {
                ((*this).Loops)
            } else {
                (1 as libc::c_char)
            });
        } else {
            (*this).Loops = (*(*this).Class).Loops;
        }
        (*this).IsToDelete = (false as u32);
        (*this).IsBrandNew = (true as u32);
        (*this).IsAlternate = (alt as u32);
        (*this).IsInvisible = (false as u32);
        if !((*this).Delay != 0) {
            (unsafe { AnimClass::Start(this) });
        }
        if (((*(*this).Class).VirtualAnim as i32) != (AnimType_ANIM_NONE as i32)) {
            (*this).VirtualAnim = {
                let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                AnimClass::construct_2(
                    __p,
                    (*(*this).Class).VirtualAnim,
                    (*this).Coord,
                    timedelay,
                    loop_,
                    alt,
                );
                __p
            };
            if !(((*this).VirtualAnim).is_null()) {
                (unsafe { AnimClass::Make_Invisible(&raw mut (*(*this).VirtualAnim)) });
            }
        } else {
            (*this).VirtualAnim = std::ptr::null_mut();
        }
    }
    pub unsafe fn to_AnimType(this: *const Self) -> AnimType {
        return (*(*this).Class).Type;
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
        return if (((*this).Delay as i32) == (0)) {
            (*this).VisibleFlags
        } else {
            0_u32
        };
    }
}
impl DefaultConstructibleUnsafe for AnimClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Object).write(std::ptr::null_mut());
        (&raw mut (*this).SortTarget).write(0_u16);
        (&raw mut (*this).OwnerHouse).write((0 as libc::c_char));
        (&raw mut (*this).Loops).write((0 as libc::c_char));
        (&raw mut (*this).IsToDelete).write(0_u32);
        (&raw mut (*this).IsBrandNew).write(0_u32);
        (&raw mut (*this).IsAlternate).write(0_u32);
        (&raw mut (*this).IsInvisible).write(0_u32);
        (&raw mut (*this).VisibleFlags).write(0_u32);
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).Delay).write(0_u8);
        (&raw mut (*this).Accum).write(0_u8);
        (&raw mut (*this).VirtualAnim).write(std::ptr::null_mut());
        (&raw mut (*this).KillTime).write(0_u64);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 24]);
        (*this).OwnerHouse = HousesType_HOUSE_NONE;
        (*this).Object = std::ptr::null_mut();
    }
}
static mut _simple_105: std::cell::LazyCell<[i16; 1]> =
    std::cell::LazyCell::new(|| unsafe { [32767_i16] });
static mut OverlapN_106: std::cell::LazyCell<[i16; 8]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_i16,
        (-64_i32 as i16),
        (-((64) + (1)) as i16),
        (-((64) - (1)) as i16),
        (-((2) * (64)) as i16),
        (-(((2) * (64)) - (1)) as i16),
        (-(((2) * (64)) + (1)) as i16),
        32767_i16,
    ]
});
static mut OverlapNW_107: std::cell::LazyCell<[i16; 8]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_i16,
        (-1_i32 as i16),
        (-64_i32 as i16),
        (-((64) + (1)) as i16),
        (-((64) + (2)) as i16),
        (-(((64) * (2)) + (2)) as i16),
        (-(((64) * (2)) + (1)) as i16),
        32767_i16,
    ]
});
static mut OverlapW_108: std::cell::LazyCell<[i16; 6]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_i16,
        (-1_i32 as i16),
        (-2_i32 as i16),
        (-((64) + (1)) as i16),
        (-((64) + (2)) as i16),
        32767_i16,
    ]
});
static mut OverlapSW_109: std::cell::LazyCell<[i16; 8]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_i16,
        (-1_i32 as i16),
        64_i16,
        (((64) - (1)) as i16),
        (((64) - (2)) as i16),
        ((((64) * (2)) - (2)) as i16),
        ((((64) * (2)) - (1)) as i16),
        32767_i16,
    ]
});
static mut OverlapS_110: std::cell::LazyCell<[i16; 8]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_i16,
        (((64) - (1)) as i16),
        64_i16,
        (((64) + (1)) as i16),
        ((((2) * (64)) + (1)) as i16),
        (((2) * (64)) as i16),
        ((((2) * (64)) - (1)) as i16),
        32767_i16,
    ]
});
static mut OverlapSE_111: std::cell::LazyCell<[i16; 8]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_i16,
        1_i16,
        64_i16,
        (((64) + (1)) as i16),
        (((64) + (2)) as i16),
        ((((64) * (2)) + (2)) as i16),
        ((((64) * (2)) + (1)) as i16),
        32767_i16,
    ]
});
static mut OverlapE_112: std::cell::LazyCell<[i16; 6]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_i16,
        1_i16,
        2_i16,
        (-((64) - (1)) as i16),
        (-((64) - (2)) as i16),
        32767_i16,
    ]
});
static mut OverlapNE_113: std::cell::LazyCell<[i16; 8]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_i16,
        1_i16,
        (-64_i32 as i16),
        (-((64) - (1)) as i16),
        (-((64) - (2)) as i16),
        (-(((64) * (2)) - (2)) as i16),
        (-(((64) * (2)) - (1)) as i16),
        32767_i16,
    ]
});
static mut OverlapIon_114: std::cell::LazyCell<[i16; 25]> = std::cell::LazyCell::new(|| unsafe {
    [
        ((((-64_i32) * (7)) - (1)) as i16),
        (((-64_i32) * (7)) as i16),
        ((((-64_i32) * (7)) + (1)) as i16),
        ((((-64_i32) * (6)) - (1)) as i16),
        (((-64_i32) * (6)) as i16),
        ((((-64_i32) * (6)) + (1)) as i16),
        ((((-64_i32) * (5)) - (1)) as i16),
        (((-64_i32) * (5)) as i16),
        ((((-64_i32) * (5)) + (1)) as i16),
        ((((-64_i32) * (4)) - (1)) as i16),
        (((-64_i32) * (4)) as i16),
        ((((-64_i32) * (4)) + (1)) as i16),
        ((((-64_i32) * (3)) - (1)) as i16),
        (((-64_i32) * (3)) as i16),
        ((((-64_i32) * (3)) + (1)) as i16),
        ((((-64_i32) * (2)) - (1)) as i16),
        (((-64_i32) * (2)) as i16),
        ((((-64_i32) * (2)) + (1)) as i16),
        ((((-64_i32) * (1)) - (1)) as i16),
        (((-64_i32) * (1)) as i16),
        ((((-64_i32) * (1)) + (1)) as i16),
        ((((-64_i32) * (0)) - (1)) as i16),
        (((-64_i32) * (0)) as i16),
        ((((-64_i32) * (0)) + (1)) as i16),
        32767_i16,
    ]
});
static mut OverlapAtom_115: std::cell::LazyCell<[i16; 16]> = std::cell::LazyCell::new(|| unsafe {
    [
        ((((-64_i32) * (2)) - (1)) as i16),
        (((-64_i32) * (2)) as i16),
        ((((-64_i32) * (2)) + (1)) as i16),
        ((((-64_i32) * (1)) - (1)) as i16),
        (((-64_i32) * (1)) as i16),
        ((((-64_i32) * (1)) + (1)) as i16),
        ((((-64_i32) * (0)) - (1)) as i16),
        (((-64_i32) * (0)) as i16),
        ((((-64_i32) * (0)) + (1)) as i16),
        ((((64) * (1)) - (1)) as i16),
        (((64) * (1)) as i16),
        ((((64) * (1)) + (1)) as i16),
        ((((64) * (2)) - (1)) as i16),
        (((64) * (2)) as i16),
        ((((64) * (2)) + (1)) as i16),
        32767_i16,
    ]
});
static mut OverlapFlag_116: std::cell::LazyCell<[i16; 7]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_i16,
        1_i16,
        (-64_i32 as i16),
        (-((64) - (1)) as i16),
        64_i16,
        (((64) + (1)) as i16),
        32767_i16,
    ]
});
static mut VTable_101: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub unsafe fn Shorten_Attached_Anims_120(mut obj: *mut ObjectClass) {
    if !(obj).is_null() {
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    AnimPoolClass::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_92)),
                    )
                }))
            {
                'for_body: {
                    let anim: *mut AnimClass = &mut (*(unsafe {
                        AnimPoolClass::Ptr(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_92)),
                            index,
                        )
                    }));
                    if (((*anim).Object) == (obj)) {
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
        if !(self.Object).is_null() {
            return (unsafe {
                Coord_Add_31(
                    (unsafe { ObjectClass::Sort_Y(&raw const (*(self.Object).cast_const())) }),
                    65536_u32,
                )
            });
        }
        if (unsafe { Target_Legal_103(self.SortTarget) }) {
            let obj: *mut ObjectClass = (unsafe { As_Object_104(self.SortTarget, true) });
            if (!(obj).is_null()) && ((*obj).IsActive != 0) {
                return (unsafe {
                    Coord_Add_31(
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
                Coord_Add_31(
                    (unsafe { self.Center_Coord() }),
                    (unsafe { XYP_COORD_24(0, -24_i32) }),
                )
            });
        }
        if (((unsafe { AnimClass::to_AnimType(&raw const (*(self as *const AnimClass))) }) as i32)
            == (AnimType_ANIM_LZ_SMOKE as i32))
        {
            return (unsafe {
                Coord_Add_31(
                    (unsafe { self.Center_Coord() }),
                    (unsafe { XYP_COORD_24(0, 14) }),
                )
            });
        }
        return (self.Coord);
    }
}
impl AnimClass {
    unsafe fn Center_Coord(&self) -> u32 {
        if !(self.Object).is_null() {
            return (unsafe {
                let _coord1: u32 = self.Coord;
                let _coord2: u32 = (unsafe {
                    ObjectClass::Center_Coord(&raw const (*(self.Object).cast_const()))
                });
                Coord_Add_31(_coord1, _coord2)
            });
        }
        return (self.Coord);
    }
}
impl AnimClass {
    unsafe fn Render(&mut self, forced: bool) -> bool {
        if (self.Delay != 0) {
            return (false);
        }
        self.IsToDisplay = (true as u32);
        return (unsafe { ObjectClass::Render((self as *mut AnimClass), forced) });
    }
}
impl AnimClass {
    unsafe fn Draw_It(&mut self, x: i32, y: i32, window: WindowNumberType) {
        let render_legacy: bool = (!(self.IsInvisible != 0))
            && ((((*self.Class).VirtualAnim as i32) == (AnimType_ANIM_NONE as i32))
                || ((window as i32) != (WindowNumberType_WINDOW_VIRTUAL as i32)));
        let render_virtual: bool = (!((self.VirtualAnim).is_null()))
            && ((window as i32) == (WindowNumberType_WINDOW_VIRTUAL as i32));
        if render_legacy {
            let shapefile: *const ::libc::c_void =
                (unsafe { ObjectTypeClass::Get_Image_Data(&raw const (*self.Class)) });
            if !(shapefile).is_null() {
                let transtable: *const ::libc::c_void = std::ptr::null();
                let shapenum: i32 = (((*self.Class).Start)
                    + (unsafe { StageClass::Fetch_Stage((self as *mut AnimClass)) }));
                let remap: *const ::libc::c_void = std::ptr::null();
                let flags: i32 = ((32) | (16));
                let width: i32 = 0;
                let height: i32 = 0;
                'switch: {
                    match { ((*self.Class).Type as i32) } {
                        __v if __v == (AnimType_ANIM_ION_CANNON as i32) => {
                            if ((window as i32) != (WindowNumberType_WINDOW_VIRTUAL as i32)) {
                                y -= ((unsafe { Get_Build_Frame_Height_117(shapefile) }) >> (1));
                            } else {
                                flags = ((flags) | (64));
                            }
                            y += 12;
                            break 'switch;
                        }
                        __v if __v == (AnimType_ANIM_RAPT_DIE as i32)
                            || __v == (AnimType_ANIM_STEG_DIE as i32)
                            || __v == (AnimType_ANIM_TREX_DIE as i32)
                            || __v == (AnimType_ANIM_TRIC_DIE as i32)
                            || __v == (AnimType_ANIM_ATOM_BLAST as i32) =>
                        {
                            transtable =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_70)).UnitShadow;
                            break 'switch;
                        }
                        __v if __v == (AnimType_ANIM_FLAG as i32) => {
                            x += (((24) / (2)) - (2));
                            y += ((((3) * (24)) / (4))
                                - (unsafe { Get_Build_Frame_Height_117(shapefile) }));
                            transtable =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_70)).UnitShadow;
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
                if (!(!(transtable).is_null())) && ((*self.Class).IsWhiteTrans != 0) {
                    transtable = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_70))
                        .WhiteTranslucentTable;
                }
                if (!(!(transtable).is_null())) && ((*self.Class).IsTranslucent != 0) {
                    transtable =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_70)).TranslucentTable;
                }
                if (self.IsAlternate != 0) {
                    flags = ((flags) | (256));
                    if ((self.OwnerHouse as i32) != (HousesType_HOUSE_NONE as i32)) {
                        remap = (unsafe {
                            HouseClass::Remap_Table(
                                &raw const (*(unsafe { HouseClass::As_Pointer(self.OwnerHouse) })
                                    .cast_const()),
                                false,
                                false,
                            )
                        });
                    } else {
                        remap = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_70))
                            .RemapTables[(HousesType_HOUSE_GOOD) as usize]
                            [(0) as usize];
                    }
                }
                if !(transtable).is_null() {
                    flags = ((flags) | (4096));
                }
                if ((window as i32) == (WindowNumberType_WINDOW_VIRTUAL as i32))
                    || ((unsafe { StageClass::Fetch_Stage((self as *mut AnimClass)) })
                        < ((*self.Class).Stages))
                {
                    (unsafe {
                        let _object: *const ObjectClass = (self as *mut AnimClass);
                        let _virtualscale: i32 = (*self.Class).VirtualScale;
                        CC_Draw_Shape_118(
                            _object,
                            shapefile,
                            shapenum,
                            x,
                            y,
                            window,
                            flags,
                            remap,
                            transtable,
                            _virtualscale,
                            width,
                            height,
                        )
                    });
                }
            }
        }
        if render_virtual {
            (unsafe { AnimClass::Make_Visible(&raw mut (*self.VirtualAnim)) });
            (unsafe { (*self.VirtualAnim).Draw_It(x, y, window) });
            (unsafe { AnimClass::Make_Invisible(&raw mut (*self.VirtualAnim)) });
        }
    }
}
impl AnimClass {
    unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        if (unsafe { ObjectClass::Mark((self as *mut AnimClass), mark) }) {
            (unsafe {
                let _cell: i16 = (unsafe { Coord_Cell_41((unsafe { self.Center_Coord() })) });
                let _list: *const i16 = (unsafe { self.Overlap_List() });
                MapClass::Refresh_Cells(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_70)),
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
        'switch: {
            match { ((*self.Class).Type as i32) } {
                __v if __v == (AnimType_ANIM_CHEM_N as i32)
                    || __v == (AnimType_ANIM_FLAME_N as i32) =>
                {
                    return (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlapN_106)).as_ptr();
                }
                __v if __v == (AnimType_ANIM_CHEM_NW as i32)
                    || __v == (AnimType_ANIM_FLAME_NW as i32) =>
                {
                    return (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlapNW_107))
                        .as_ptr();
                }
                __v if __v == (AnimType_ANIM_CHEM_W as i32)
                    || __v == (AnimType_ANIM_FLAME_W as i32) =>
                {
                    return (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlapW_108)).as_ptr();
                }
                __v if __v == (AnimType_ANIM_CHEM_SW as i32)
                    || __v == (AnimType_ANIM_FLAME_SW as i32) =>
                {
                    return (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlapSW_109))
                        .as_ptr();
                }
                __v if __v == (AnimType_ANIM_CHEM_S as i32)
                    || __v == (AnimType_ANIM_FLAME_S as i32) =>
                {
                    return (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlapS_110)).as_ptr();
                }
                __v if __v == (AnimType_ANIM_CHEM_SE as i32)
                    || __v == (AnimType_ANIM_FLAME_SE as i32) =>
                {
                    return (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlapSE_111))
                        .as_ptr();
                }
                __v if __v == (AnimType_ANIM_CHEM_E as i32)
                    || __v == (AnimType_ANIM_FLAME_E as i32) =>
                {
                    return (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlapE_112)).as_ptr();
                }
                __v if __v == (AnimType_ANIM_CHEM_NE as i32)
                    || __v == (AnimType_ANIM_FLAME_NE as i32) =>
                {
                    return (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlapNE_113))
                        .as_ptr();
                }
                __v if __v == (AnimType_ANIM_ION_CANNON as i32) => {
                    return (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlapIon_114))
                        .as_ptr();
                }
                __v if __v == (AnimType_ANIM_ATOM_BLAST as i32) => {
                    return (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlapAtom_115))
                        .as_ptr();
                }
                __v if __v == (AnimType_ANIM_FLAG as i32) => {
                    return (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlapFlag_116))
                        .as_ptr();
                }
                _ => {
                    break 'switch;
                }
            }
        };
        return (unsafe {
            let _coord: u32 = (unsafe { self.Center_Coord() });
            let _maxsize: i32 = (*self.Class).Size;
            Coord_Spillage_List_58(_coord, _maxsize)
        });
    }
}
impl AnimClass {
    unsafe fn Occupy_List(&self) -> *const i16 {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut _simple_105)).as_mut_ptr())
            .cast_const();
    }
}
impl AnimClass {
    pub unsafe fn Init() {
        let mut ptr: *mut AnimClass = std::ptr::null_mut();
        (unsafe {
            AnimPoolClass::Free_All(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_92)),
            )
        });
        ptr = {
            let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut VTable_101)) =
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
impl AnimClass {
    pub unsafe fn operator_new(mut _a0: usize) -> *mut ::libc::c_void {
        let mut ptr: *mut ::libc::c_void = (unsafe {
            AnimPoolClass::Allocate(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_92)),
            )
        });
        if !(ptr).is_null() {
            (unsafe { AbstractClass::Set_Active(&raw mut (*(ptr as *mut AnimClass))) });
        }
        return (ptr);
    }
}
impl AnimClass {
    pub unsafe fn operator_delete(mut ptr: *mut ::libc::c_void) {
        if !(ptr).is_null() {
            (*(ptr as *mut AnimClass)).IsActive = (false as u32);
        }
        (unsafe {
            AnimPoolClass::Free(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_92)),
                (ptr as *mut AnimClass),
            )
        });
    }
}
impl AnimClass {}
impl DestructibleUnsafe for AnimClass {
    unsafe fn destroy(this: *mut Self) {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_64)) {
            if !((*this).Object).is_null() {
                (unsafe {
                    let _object: *const ObjectClass = this;
                    let _layer: LayerType = (unsafe { (*(this).cast_const()).In_Which_Layer() });
                    MapClass::Remove(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_70)),
                        _object,
                        _layer,
                    )
                });
                let index: i32 = 0_i32;
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        AnimPoolClass::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_92)),
                        )
                    }))
                {
                    'for_body: {
                        if ((unsafe {
                            AnimPoolClass::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Anims_92,
                                )),
                                index,
                            )
                        }) != (this))
                            && (((*(unsafe {
                                AnimPoolClass::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Anims_92,
                                    )),
                                    index,
                                )
                            }))
                            .Object)
                                == ((*this).Object))
                        {
                            break 'loop_;
                        }
                    }
                    index.postfix_inc();
                }
                if ((index)
                    == (unsafe {
                        AnimPoolClass::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_92)),
                        )
                    }))
                {
                    (unsafe { ObjectClass::Fire_Out(&raw mut (*(*this).Object)) });
                    if (((unsafe {
                        ObjectClass::In_Which_Layer(&raw const (*((*this).Object).cast_const()))
                    }) as i32)
                        == (LayerType_LAYER_GROUND as i32))
                    {
                        (unsafe {
                            ObjectClass::Mark(&raw mut (*(*this).Object), MarkType_MARK_OVERLAP_UP)
                        });
                    }
                    (*(*this).Object).IsAnimAttached = (false as u32);
                    if (((unsafe {
                        ObjectClass::In_Which_Layer(&raw const (*((*this).Object).cast_const()))
                    }) as i32)
                        == (LayerType_LAYER_GROUND as i32))
                    {
                        (unsafe {
                            ObjectClass::Mark(
                                &raw mut (*(*this).Object),
                                MarkType_MARK_OVERLAP_DOWN,
                            )
                        });
                    }
                }
                (*this).Coord = (unsafe {
                    let _coord1: u32 = (unsafe {
                        ObjectClass::Center_Coord(&raw const (*((*this).Object).cast_const()))
                    });
                    let _coord2: u32 = (*this).Coord;
                    Coord_Add_31(_coord1, _coord2)
                });
                (*this).Object = std::ptr::null_mut();
            }
            (unsafe { ObjectClass::Limbo(this) });
        }
    }
}
impl AnimClass {
    unsafe fn AI(&mut self) {
        if (!(self.Delay != 0)) && ((*self.Class).IsGroundLayer != 0) {
            (unsafe {
                let _cell: i16 = (unsafe { Coord_Cell_41((unsafe { self.Center_Coord() })) });
                let _list: *const i16 = (unsafe { self.Overlap_List() });
                MapClass::Refresh_Cells(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_70)),
                    _cell,
                    _list,
                )
            });
        }
        if (((*self.Class).Type as i32) == (AnimType_ANIM_LZ_SMOKE as i32))
            && (unsafe {
                CellClass::Cell_Building(
                    &raw const (*(unsafe {
                        MapClass::operator_index_4(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_70)),
                            (unsafe { Coord_Cell_41((unsafe { self.Center_Coord() })) }),
                        )
                    })),
                )
            })
        {
            self.IsToDelete = (true as u32);
        }
        if ((self.KillTime) > (0_u64)) {
            let ft: FILETIME = <FILETIME>::default();
            (unsafe { GetSystemTimeAsFileTime_119((&mut ft as *mut FILETIME)) });
            let now: u64 =
                (ft.dwLowDateTime as u64).wrapping_add(((ft.dwHighDateTime as u64) << (32_u64)));
            if ((now) >= (self.KillTime)) {
                self.IsToDelete = (true as u32);
            }
        }
        if (self.IsToDelete != 0) {
            (unsafe { AbstractClass::Delete_This((self as *mut AnimClass)) });
            return;
        }
        if (self.IsBrandNew != 0) {
            self.IsBrandNew = (false as u32);
            return;
        }
        if (((*self.Class).Stages) == (-1_i32)) {
            (*(&raw const (*self.Class).Stages).cast_mut()) = (unsafe {
                Get_Build_Frame_Count_102(
                    (unsafe { ObjectTypeClass::Get_Image_Data(&raw const (*self.Class)) }),
                )
            });
        }
        if (((*self.Class).LoopEnd) == (-1_i32)) {
            (*(&raw const (*self.Class).LoopEnd).cast_mut()) = (*self.Class).Stages;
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
                if ((!(self.Object).is_null()) && ((*self.Class).Damage != 0))
                    && ((stage) < ((*self.Class).Stages))
                {
                    let accum: u32 = (self.Accum as u32);
                    accum = (accum).wrapping_add((*self.Class).Damage);
                    if ((accum) > (255_u32)) {
                        let damage: i32 = (((accum) >> (8)) as i32);
                        if (((unsafe {
                            ObjectClass::Take_Damage(
                                &raw mut (*self.Object),
                                damage,
                                0,
                                WarheadType_WARHEAD_FIRE,
                                std::ptr::null_mut(),
                            )
                        }) as i32)
                            == (ResultType_RESULT_DESTROYED as i32))
                        {
                            if !((self.VirtualAnim).is_null()) {
                                (unsafe {
                                    AbstractClass::Delete_This(&raw mut (*self.VirtualAnim))
                                });
                            }
                            (unsafe { AbstractClass::Delete_This((self as *mut AnimClass)) });
                            return;
                        }
                    }
                    self.Accum = (((accum) & (255_u32)) as u8);
                }
                if ((((*self.Class).Start) + (stage)) == ((*self.Class).Biggest)) {
                    (unsafe { AnimClass::Middle((self as *mut AnimClass)) });
                }
                if (((self.Loops as i32) <= (1)) && ((stage) >= ((*self.Class).Stages)))
                    || (((self.Loops as i32) > (1))
                        && ((stage) >= (((*self.Class).LoopEnd) - ((*self.Class).Start))))
                {
                    if ((self.Loops as i32) > (0)) {
                        self.Loops.postfix_dec();
                    }
                    if ((self.Loops as i32) != (0)) {
                        (unsafe {
                            let _stage: i32 = (*self.Class).LoopStart;
                            StageClass::Set_Stage((self as *mut AnimClass), _stage)
                        });
                    } else {
                        if (((*self.Class).VirtualAnim as i32) != (AnimType_ANIM_NONE as i32)) {
                            (unsafe { AnimClass::Make_Invisible((self as *mut AnimClass)) });
                            if (self.VirtualAnim).is_null() {
                                if (((*self.Class).ChainTo as i32) != (AnimType_ANIM_NONE as i32)) {
                                    (unsafe { AnimClass::Chain((self as *mut AnimClass)) });
                                } else {
                                    (unsafe {
                                        AbstractClass::Delete_This((self as *mut AnimClass))
                                    });
                                }
                            }
                        } else {
                            if (((*self.Class).VirtualStages) < (0))
                                || ((stage) >= ((*self.Class).VirtualStages))
                            {
                                if (((*self.Class).ChainTo as i32) != (AnimType_ANIM_NONE as i32)) {
                                    (unsafe { AnimClass::Chain((self as *mut AnimClass)) });
                                } else {
                                    (unsafe {
                                        AbstractClass::Delete_This((self as *mut AnimClass))
                                    });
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
        if !(!(obj).is_null()) {
            return;
        }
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
        (unsafe {
            let _object: *const ObjectClass = this;
            let _layer: LayerType = (unsafe { (*(this).cast_const()).In_Which_Layer() });
            MapClass::Remove(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_70)),
                _object,
                _layer,
            )
        });
        (*this).Object = obj;
        (unsafe {
            let _object: *const ObjectClass = this;
            let _layer: LayerType = (unsafe { (*(this).cast_const()).In_Which_Layer() });
            MapClass::Submit(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_70)),
                _object,
                _layer,
            )
        });
        (*this).Coord = (unsafe {
            Coord_Sub_32(
                (*this).Coord,
                (unsafe { ObjectClass::Center_Coord(&raw const (*(obj).cast_const())) }),
            )
        });
    }
}
impl AnimClass {
    pub unsafe fn Sort_Above(this: *mut Self, mut target: u16) {
        (*this).SortTarget = target;
    }
}
impl AnimClass {
    unsafe fn In_Which_Layer(&self) -> LayerType {
        if (!(self.Object).is_null()) || ((*self.Class).IsGroundLayer != 0) {
            return (LayerType_LAYER_GROUND);
        }
        return (LayerType_LAYER_AIR);
    }
}
impl AnimClass {
    unsafe fn Start(this: *mut Self) {
        let mut cell: i16 = (unsafe { Coord_Cell_41((*this).Coord) });
        (unsafe { (*this).Mark(MarkType_MARK_CHANGE) });
        (unsafe {
            let _sound: VocType = (*(*this).Class).Sound;
            let _coord: u32 = (*this).Coord;
            Sound_Effect_121(_sound, _coord)
        });
        if !((*(*this).Class).Biggest != 0) {
            (unsafe { AnimClass::Middle(this) });
        }
        if ((!(!((*this).Object).is_null())) && ((*(*this).Class).IsSticky != 0))
            && (unsafe {
                MapClass::In_Radar(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_70)),
                    cell,
                )
            })
        {
            let mut unit: *mut UnitClass = (unsafe {
                CellClass::Cell_Unit(
                    &raw const (*(unsafe {
                        MapClass::operator_index_4(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_70)),
                            cell,
                        )
                    })),
                )
            });
            if (!(unit).is_null())
                && (unsafe { UnitClass::operator_eq(&raw const (*unit), UnitType_UNIT_GUNBOAT) })
            {
                (unsafe { AnimClass::Attach_To(this, unit) });
            }
        }
    }
}
impl AnimClass {
    unsafe fn Middle(this: *mut Self) {
        let mut cell: i16 =
            (unsafe { Coord_Cell_41((unsafe { (*(this).cast_const()).Center_Coord() })) });
        let mut cellptr: *mut CellClass = (&mut (*(unsafe {
            MapClass::operator_index_4(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_70)),
                cell,
            )
        })) as *mut CellClass);
        if (((*(*this).Class).Type as i32) == (AnimType_ANIM_ATOM_BLAST as i32)) {
            let mut building: *mut BuildingClass = std::ptr::null_mut();
            let mut backup: *mut TechnoClass = std::ptr::null_mut();
            if (((*this).OwnerHouse as i32) != (HousesType_HOUSE_NONE as i32)) {
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            LogicStub::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Logic_71,
                                )),
                            )
                        }))
                    {
                        'for_body: {
                            let mut obj: *mut ObjectClass = (unsafe {
                                LogicStub::operator_index(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Logic_71,
                                    )),
                                    index,
                                )
                            });
                            if ((!(obj).is_null())
                                && (unsafe {
                                    ObjectClass::Is_Techno(&raw const (*(obj).cast_const()))
                                }))
                                && (((unsafe {
                                    ObjectClass::Owner(&raw const (*(obj).cast_const()))
                                }) as i32)
                                    == ((*this).OwnerHouse as i32))
                            {
                                backup = (obj as *mut TechnoClass);
                                if (((unsafe { AbstractClass::What_Am_I(&raw const (*obj)) })
                                    as i32)
                                    == (RTTIType_RTTI_BUILDING as i32))
                                    && (unsafe {
                                        BuildingClass::operator_eq(
                                            &raw const (*(obj as *mut BuildingClass)),
                                            StructType_STRUCT_TEMPLE,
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
                if !(!(building).is_null()) {
                    building = (backup as *mut BuildingClass);
                }
            }
            let mut radius: i32 = 3;
            let mut rawdamage: i32 = 200;
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_0))
                == (GameEnum_GAME_NORMAL as i32))
            {
                radius = 4;
                rawdamage = 1000;
                (unsafe {
                    Fade_Palette_To_122(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut WhitePalette_72)),
                        30,
                        std::ptr::null(),
                    )
                });
            }
            {
                let mut x: i32 = -radius;
                'loop_: while ((x) <= (radius)) {
                    'for_body: {
                        {
                            let mut y: i32 = -radius;
                            'loop_: while ((y) <= (radius)) {
                                'for_body: {
                                    let mut xpos: i32 = ((unsafe { Cell_X_20(cell) }) + (x));
                                    let mut ypos: i32 = ((unsafe { Cell_Y_21(cell) }) + (y));
                                    if ((xpos as u32) > (64_u32)) {
                                        break 'for_body;
                                    }
                                    if ((ypos as u32) > (64_u32)) {
                                        break 'for_body;
                                    }
                                    let mut tcell: i16 = (unsafe { XY_Cell_26(xpos, ypos) });
                                    if !(unsafe {
                                        MapClass::In_Radar(
                                            &raw const (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_70,
                                            )),
                                            tcell,
                                        )
                                    }) {
                                        break 'for_body;
                                    }
                                    let mut damage: i32 = ((rawdamage)
                                        / (((if ((radius) < (0)) {
                                            -(radius)
                                        } else {
                                            (radius)
                                        }) / (2))
                                            + (1)));
                                    (unsafe {
                                        Explosion_Damage_123(
                                            (unsafe { Cell_Coord_27(tcell) }),
                                            damage,
                                            building,
                                            WarheadType_WARHEAD_FIRE,
                                        )
                                    });
                                    {
                                        let __p: *mut SmudgeClass =
                                            Box::leak(Box::new(<SmudgeClass>::zero_init()));
                                        SmudgeClass::construct_2(
                                            __p,
                                            (unsafe {
                                                Random_Pick_45(
                                                    SmudgeType_SMUDGE_SCORCH1,
                                                    SmudgeType_SMUDGE_SCORCH6,
                                                )
                                            }),
                                            (unsafe { Cell_Coord_27(tcell) }),
                                        );
                                        __p
                                    };
                                }
                                y.postfix_inc();
                            }
                        }
                    }
                    x.postfix_inc();
                }
            }
            (unsafe { Shake_The_Screen_124(3) });
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_0))
                == (GameEnum_GAME_NORMAL as i32))
            {
                (unsafe {
                    Fade_Palette_To_122(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_73)),
                        15,
                        std::ptr::null(),
                    )
                });
            }
        }
        if ((*(*this).Class).IsScorcher != 0) {
            {
                let __p: *mut SmudgeClass = Box::leak(Box::new(<SmudgeClass>::zero_init()));
                SmudgeClass::construct_2(
                    __p,
                    (unsafe {
                        Random_Pick_45(SmudgeType_SMUDGE_SCORCH1, SmudgeType_SMUDGE_SCORCH6)
                    }),
                    (unsafe { (*(this).cast_const()).Center_Coord() }),
                );
                __p
            };
        }
        if ((*(*this).Class).IsCraterForming != 0) {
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
        if ((*(*this).Class).IsFlameThrower != 0) {
            let mut c2: u32 = (unsafe {
                let _start: u32 = (unsafe { (*(this).cast_const()).Center_Coord() });
                let _dir: u8 = (((((*(*this).Class).Type as i32) - (AnimType_ANIM_FLAME_N as i32))
                    << (5)) as u8);
                Coord_Move_53(_start, _dir, 224_u16)
            });
            let mut cell: i16 = (unsafe { Coord_Cell_41(c2) });
            let mut c3: u32 = (unsafe {
                MapClass::Closest_Free_Spot(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_70)),
                    (unsafe {
                        let _start: u32 = (unsafe { (*(this).cast_const()).Center_Coord() });
                        let _dir: u8 = (((((*(*this).Class).Type as i32)
                            - (AnimType_ANIM_FLAME_N as i32))
                            << (5)) as u8);
                        Coord_Move_53(_start, _dir, 320_u16)
                    }),
                    true,
                )
            });
            c2 = (unsafe {
                MapClass::Closest_Free_Spot(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_70)),
                    c2,
                    true,
                )
            });
            if (c3 != 0) && ((unsafe { Random_Pick_44(0, 1) }) == (1)) {
                if !(!(unsafe {
                    CellClass::Cell_Terrain(
                        &raw const (*(unsafe {
                            MapClass::operator_index_4(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_70)),
                                (unsafe { Coord_Cell_41(c3) }),
                            )
                        })),
                    )
                })
                .is_null())
                {
                    {
                        let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                        AnimClass::construct_2(
                            __p,
                            AnimType_ANIM_FIRE_SMALL,
                            c3,
                            0_u8,
                            (2 as libc::c_char),
                            false,
                        );
                        __p
                    };
                }
            }
            if (c2 != 0) && ((unsafe { Random_Pick_44(0, 1) }) == (1)) {
                if !(!(unsafe {
                    CellClass::Cell_Terrain(
                        &raw const (*(unsafe {
                            MapClass::operator_index_4(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_70)),
                                (unsafe { Coord_Cell_41(c2) }),
                            )
                        })),
                    )
                })
                .is_null())
                {
                    {
                        let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                        AnimClass::construct_2(
                            __p,
                            AnimType_ANIM_FIRE_SMALL,
                            c2,
                            0_u8,
                            (2 as libc::c_char),
                            false,
                        );
                        __p
                    };
                }
            }
            {
                let __p: *mut SmudgeClass = Box::leak(Box::new(<SmudgeClass>::zero_init()));
                SmudgeClass::construct_2(__p, SmudgeType_SMUDGE_SCORCH1, c2);
                __p
            };
            if (c3 != 0) && ((unsafe { Random_Pick_44(0, 1) }) == (1)) {
                if !(!(unsafe {
                    CellClass::Cell_Terrain(
                        &raw const (*(unsafe {
                            MapClass::operator_index_4(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_70)),
                                (unsafe { Coord_Cell_41(c3) }),
                            )
                        })),
                    )
                })
                .is_null())
                {
                    {
                        let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                        AnimClass::construct_2(
                            __p,
                            AnimType_ANIM_SMOKE_M,
                            c3,
                            0_u8,
                            (1 as libc::c_char),
                            false,
                        );
                        __p
                    };
                }
            }
        }
        let mut newanim: *mut AnimClass = std::ptr::null_mut();
        'switch: {
            match { ((*(*this).Class).Type as i32) } {
                __v if __v == (AnimType_ANIM_ION_CANNON as i32) => {
                    {
                        let mut building: *mut BuildingClass = std::ptr::null_mut();
                        let mut backup: *mut TechnoClass = std::ptr::null_mut();
                        if (((*this).OwnerHouse as i32) != (HousesType_HOUSE_NONE as i32)) {
                            {
                                let mut index: i32 = 0;
                                'loop_: while ((index)
                                    < (unsafe {
                                        LogicStub::Count(
                                            &raw const (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Logic_71,
                                            )),
                                        )
                                    }))
                                {
                                    'for_body: {
                                        let mut obj: *mut ObjectClass = (unsafe {
                                            LogicStub::operator_index(
                                                &raw const (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Logic_71,
                                                )),
                                                index,
                                            )
                                        });
                                        if (((!(obj).is_null())
                                            && (unsafe {
                                                ObjectClass::Is_Techno(
                                                    &raw const (*(obj).cast_const()),
                                                )
                                            }))
                                            && (((unsafe {
                                                ObjectClass::Owner(&raw const (*(obj).cast_const()))
                                            })
                                                as i32)
                                                == ((*this).OwnerHouse as i32)))
                                            && (!((*obj).IsInLimbo != 0))
                                        {
                                            backup = (obj as *mut TechnoClass);
                                            if (((unsafe {
                                                AbstractClass::What_Am_I(&raw const (*obj))
                                            })
                                                as i32)
                                                == (RTTIType_RTTI_BUILDING as i32))
                                                && (unsafe {
                                                    BuildingClass::operator_eq(
                                                        &raw const (*(obj as *mut BuildingClass)),
                                                        StructType_STRUCT_EYE,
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
                            if !(!(building).is_null()) {
                                building = (backup as *mut BuildingClass);
                            }
                        }
                        (unsafe {
                            Explosion_Damage_123(
                                (unsafe { (*(this).cast_const()).Center_Coord() }),
                                600,
                                building,
                                WarheadType_WARHEAD_PB,
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (AnimType_ANIM_NAPALM1 as i32)
                    || __v == (AnimType_ANIM_NAPALM2 as i32)
                    || __v == (AnimType_ANIM_NAPALM3 as i32) =>
                {
                    {
                        let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                        AnimClass::construct_2(
                            __p,
                            AnimType_ANIM_FIRE_SMALL,
                            (unsafe {
                                MapClass::Closest_Free_Spot(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_70,
                                    )),
                                    (unsafe {
                                        Coord_Scatter_54(
                                            (unsafe { (*(this).cast_const()).Center_Coord() }),
                                            64_u32,
                                            false,
                                        )
                                    }),
                                    true,
                                )
                            }),
                            0_u8,
                            ((if ((unsafe { Random_Pick_44(0, 1) }) == (1)) {
                                1
                            } else {
                                2
                            }) as libc::c_char),
                            false,
                        );
                        __p
                    };
                    if ((unsafe { Random_Pick_44(0, 1) }) == (1)) {
                        {
                            let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                            AnimClass::construct_2(
                                __p,
                                AnimType_ANIM_FIRE_SMALL,
                                (unsafe {
                                    MapClass::Closest_Free_Spot(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_70,
                                        )),
                                        (unsafe {
                                            Coord_Scatter_54(
                                                (unsafe { (*(this).cast_const()).Center_Coord() }),
                                                160_u32,
                                                false,
                                            )
                                        }),
                                        true,
                                    )
                                }),
                                0_u8,
                                ((if ((unsafe { Random_Pick_44(0, 1) }) == (1)) {
                                    1
                                } else {
                                    2
                                }) as libc::c_char),
                                false,
                            );
                            __p
                        };
                    }
                    if ((unsafe { Random_Pick_44(0, 1) }) == (1)) {
                        {
                            let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                            AnimClass::construct_2(
                                __p,
                                AnimType_ANIM_FIRE_MED,
                                (unsafe {
                                    MapClass::Closest_Free_Spot(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_70,
                                        )),
                                        (unsafe {
                                            Coord_Scatter_54(
                                                (unsafe { (*(this).cast_const()).Center_Coord() }),
                                                112_u32,
                                                false,
                                            )
                                        }),
                                        true,
                                    )
                                }),
                                0_u8,
                                ((if ((unsafe { Random_Pick_44(0, 1) }) == (1)) {
                                    1
                                } else {
                                    2
                                }) as libc::c_char),
                                false,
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
                        AnimClass::construct_2(
                            __p,
                            AnimType_ANIM_FIRE_SMALL,
                            (unsafe { (*(this).cast_const()).Center_Coord() }),
                            0_u8,
                            ((if ((unsafe { Random_Pick_44(0, 1) }) == (1)) {
                                1
                            } else {
                                2
                            }) as libc::c_char),
                            false,
                        );
                        __p
                    };
                    if (!(newanim).is_null()) && (!((*this).Object).is_null()) {
                        (unsafe { AnimClass::Attach_To(&raw mut (*newanim), (*this).Object) });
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
        if (((*(*this).Class).ChainTo as i32) != (AnimType_ANIM_NONE as i32)) {
            (*(&raw const (*this).Class).cast_mut()) =
                (unsafe { AnimTypeClass::As_Reference((*(*this).Class).ChainTo) }).cast_const();
            if ((*(*this).Class).IsNormalized != 0) {
                (unsafe {
                    let _rate: u8 = ((unsafe {
                        OptionsClass::Normalize_Delay(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Options_100,
                            )),
                            ((*(*this).Class).Delay as i32),
                        )
                    }) as u8);
                    StageClass::Set_Rate(this, _rate)
                });
            } else {
                (unsafe {
                    let _rate: u8 = (*(*this).Class).Delay;
                    StageClass::Set_Rate(this, _rate)
                });
            }
            (unsafe {
                let _stage: i32 = (*(*this).Class).Start;
                StageClass::Set_Stage(this, _stage)
            });
        }
    }
}
impl AnimClass {
    unsafe fn As_Target(&self) -> u16 {
        return (unsafe {
            Build_Target_8(
                (KindType_KIND_ANIMATION as i32),
                (unsafe {
                    AnimPoolClass::ID(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_92)),
                        (self as *const AnimClass),
                    )
                }),
            )
        });
    }
}
impl AnimClass {
    unsafe fn Adjust_Coord(this: *mut Self, mut coord: u32) -> u32 {
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        'switch: {
            match { ((*(*this).Class).Type as i32) } {
                __v if __v == (AnimType_ANIM_ATOM_DOOR as i32) => {
                    x = -1_i32;
                    y = -36_i32;
                    break 'switch;
                }
                _ => {
                    return (coord);
                }
            }
        };
        let mut addval: u32 = (unsafe { XYPixel_Coord_25(x, y) });
        coord = (unsafe { Coord_Add_31(coord, addval) });
        return (coord);
    }
}
impl AnimClass {
    unsafe fn Detach(&mut self, target: u16, all: bool) {
        if all {
            if (!(self.VirtualAnim).is_null())
                && (((unsafe { (*(self.VirtualAnim).cast_const()).As_Target() }) as i32)
                    == (target as i32))
            {
                self.VirtualAnim = std::ptr::null_mut();
                if (self.IsInvisible != 0) {
                    self.IsToDelete = (true as u32);
                }
            }
            if (!(self.Object).is_null())
                && (((unsafe { AbstractClass::As_Target(&raw const (*self.Object)) }) as i32)
                    == (target as i32))
            {
                (unsafe {
                    let _object: *const ObjectClass = (self as *mut AnimClass);
                    let _layer: LayerType = (unsafe { self.In_Which_Layer() });
                    MapClass::Remove(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_70)),
                        _object,
                        _layer,
                    )
                });
                self.Object = std::ptr::null_mut();
                self.IsToDelete = (true as u32);
            }
        }
    }
}
impl AnimClass {
    unsafe fn Set_Owner(&mut self, owner: HousesType) {
        self.OwnerHouse = owner;
        if !((self.VirtualAnim).is_null()) {
            (unsafe { (*self.VirtualAnim).Set_Owner(owner) });
        }
    }
}
impl AnimClass {
    pub unsafe fn Set_Visible_Flags(this: *mut Self, mut flags: u32) {
        (*this).VisibleFlags = flags;
        if !(((*this).VirtualAnim).is_null()) {
            (unsafe { AnimClass::Set_Visible_Flags(&raw mut (*(*this).VirtualAnim), flags) });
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
impl SmudgeClass {
    pub unsafe fn construct_2(this: *mut Self, mut type_: SmudgeType, mut coord: u32) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).Coord).write(coord);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CtorCalls_95)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LastType_96)) = type_;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LastCoord_97)) = coord;
    }
}
pub static mut Session_1: std::cell::LazyCell<SessionStub> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: SessionStub = <SessionStub>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Frame_63: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut GameActive_64: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut ScenarioInit_65: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut RandomPickCalls_43: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut GameToPlay_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut WhitePaletteStorage_125: std::cell::LazyCell<[u8; 4]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 4] });
pub static mut GamePaletteStorage_126: std::cell::LazyCell<[u8; 4]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 4] });
pub static mut WhitePalette_72: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe {
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut WhitePaletteStorage_125)).as_mut_ptr()
            as *const ::libc::c_void)
    });
pub static mut GamePalette_73: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe {
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut GamePaletteStorage_126)).as_mut_ptr()
            as *const ::libc::c_void)
    });
pub static mut FadeCalls_89: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut FadeLastPalette_90: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut FadeLastTicks_91: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn Fade_Palette_To_122(
    mut palette: *const ::libc::c_void,
    mut ticks: i32,
    mut adj: *const ::libc::c_void,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FadeCalls_89)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FadeLastPalette_90)) = palette;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FadeLastTicks_91)) = ticks;
}
pub static mut PlayerPtr_66: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut Map_70: std::cell::LazyCell<MapClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: MapClass = <MapClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Logic_71: std::cell::LazyCell<LogicStub> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: LogicStub = <LogicStub>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut StubMapCells_69: std::cell::LazyCell<[CellClass; 4096]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 4096, _>(|_| {
            let mut __v: CellClass = <CellClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut DrawShapeCalls_74: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawShapeLastX_75: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawShapeLastY_76: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawShapeLastNum_77: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawShapeLastWindow_78: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawShapeLastFlags_79: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawShapeLastShape_80: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut DrawShapeLastFading_81: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut DrawShapeLastGhost_82: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut DrawShapeLastObj_83: std::cell::LazyCell<*const ObjectClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut ExplosionCalls_84: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ExplosionLastCoord_85: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut ExplosionLastStrength_86: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ExplosionLastWarhead_87: std::cell::LazyCell<WarheadType> =
    std::cell::LazyCell::new(|| unsafe { WarheadType_WARHEAD_NONE });
pub static mut ExplosionLastSource_88: std::cell::LazyCell<*mut TechnoClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut ShortenCalls_127: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ExplosionVictim_128: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut ANIM_POOL_SLOTS_129: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 32 });
pub static mut AnimStorage_130: std::cell::LazyCell<[[u8; 264]; 32]> =
    std::cell::LazyCell::new(|| unsafe { [[0_u8; 264]; 32] });
pub static mut AnimSlotUsed_131: std::cell::LazyCell<[bool; 32]> =
    std::cell::LazyCell::new(|| unsafe { [false; 32] });
pub unsafe fn Anim_Slot_Index_132(mut ptr: *const AnimClass) -> i32 {
    if (ptr).is_null() {
        return (-1_i32);
    }
    let mut raw_: *const u8 = (ptr as *const u8);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut ANIM_POOL_SLOTS_129)))
        {
            'for_body: {
                if ((raw_)
                    == (((*std::cell::LazyCell::force_mut(&mut *&raw mut AnimStorage_130))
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
pub static mut AnimTypeSlots_133: std::cell::LazyCell<[AnimTypeClass; 86]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 86, _>(|_| {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut FixtureRegistry_134: std::cell::LazyCell<[*mut ObjectClass; 128]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 128] });
pub static mut FixtureRegistryCount_135: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
impl AnimPoolClass {
    pub unsafe fn ID(this: *const Self, mut ptr: *const AnimClass) -> i32 {
        let mut slot: i32 = (unsafe { Anim_Slot_Index_132(ptr) });
        return (if ((slot) < (0)) { 0 } else { ((slot) + (1)) });
    }
}
impl AnimPoolClass {
    pub unsafe fn Allocate(this: *mut Self) -> *mut ::libc::c_void {
        (*this).AllocateCalls.postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*std::cell::LazyCell::force_mut(&mut *&raw mut ANIM_POOL_SLOTS_129)))
            {
                'for_body: {
                    if !((*std::cell::LazyCell::force_mut(&mut *&raw mut AnimSlotUsed_131))
                        [(i) as usize])
                    {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut AnimSlotUsed_131))
                            [(i) as usize] = true;
                        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut AnimStorage_130))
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
                < (*std::cell::LazyCell::force_mut(&mut *&raw mut ANIM_POOL_SLOTS_129)))
            {
                'for_body: {
                    if (*std::cell::LazyCell::force_mut(&mut *&raw mut AnimSlotUsed_131))
                        [(i) as usize]
                    {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut AnimSlotUsed_131))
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
        let mut slot: i32 = (unsafe { Anim_Slot_Index_132((ptr).cast_const()) });
        if ((slot) >= (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut AnimSlotUsed_131))[(slot) as usize] =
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
                < (*std::cell::LazyCell::force_mut(&mut *&raw mut ANIM_POOL_SLOTS_129)))
            {
                'for_body: {
                    if (*std::cell::LazyCell::force_mut(&mut *&raw mut AnimSlotUsed_131))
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
                < (*std::cell::LazyCell::force_mut(&mut *&raw mut ANIM_POOL_SLOTS_129)))
            {
                'for_body: {
                    if (*std::cell::LazyCell::force_mut(&mut *&raw mut AnimSlotUsed_131))
                        [(i) as usize]
                    {
                        if ((seen) == (index)) {
                            return ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut AnimStorage_130,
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
pub static mut Anims_92: std::cell::LazyCell<AnimPoolClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimPoolClass = <AnimPoolClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
impl AbstractClass {
    pub unsafe fn Delete_This(this: *mut Self) {
        {
            let __p = (this as *mut AnimClass);
            if !__p.is_null() {
                DestructibleUnsafe::destroy(__p);
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl AnimTypeClass {
    pub unsafe fn As_Reference(mut type_: AnimType) -> *mut AnimTypeClass {
        let mut idx: i32 = ((type_ as i32) + (1));
        if ((idx) < (0)) {
            idx = 0;
        }
        if ((idx) >= (86)) {
            idx = 85;
        }
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut AnimTypeSlots_133))
            [(idx) as usize]);
    }
}
pub unsafe fn AnimStub_TypeSlot_136(mut type_: i32) -> *mut AnimTypeClass {
    let mut idx: i32 = ((type_) + (1));
    if ((idx) < (0)) || ((idx) >= (86)) {
        return std::ptr::null_mut();
    }
    return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut AnimTypeSlots_133))[(idx) as usize]
        as *mut AnimTypeClass);
}
pub unsafe fn Stub_RegisterObject_137(mut obj: *mut ObjectClass) {
    if (obj).is_null() {
        return;
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i)
            < (*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistryCount_135)))
        {
            'for_body: {
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistry_134))
                    [(i) as usize])
                    == (obj))
                {
                    return;
                }
            }
            i.postfix_inc();
        }
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistryCount_135)) < (128)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistry_134))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistryCount_135))
                .postfix_inc()) as usize] = obj;
    }
}
pub unsafe fn Stub_UnregisterObject_138(mut obj: *mut ObjectClass) {
    {
        let mut i: i32 = 0;
        'loop_: while ((i)
            < (*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistryCount_135)))
        {
            'for_body: {
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistry_134))
                    [(i) as usize])
                    == (obj))
                {
                    {
                        let mut j: i32 = ((i) + (1));
                        'loop_: while ((j)
                            < (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut FixtureRegistryCount_135,
                            )))
                        {
                            'for_body: {
                                (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut FixtureRegistry_134,
                                ))[((j) - (1)) as usize] = (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut FixtureRegistry_134,
                                ))[(j) as usize];
                            }
                            j.postfix_inc();
                        }
                    }
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistryCount_135))
                        .postfix_dec();
                    return;
                }
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn Stub_ResetRegistry_139() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistryCount_135)) = 0;
}
pub unsafe fn Registry_Find_140(mut target: u16) -> *mut ObjectClass {
    let mut kind: i32 = (unsafe { Target_Kind_9(target) });
    let mut val: i32 = (unsafe { Target_Value_10(target) });
    {
        let mut i: i32 = 0;
        'loop_: while ((i)
            < (*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistryCount_135)))
        {
            'for_body: {
                let mut obj: *mut ObjectClass =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut FixtureRegistry_134))
                        [(i) as usize];
                if ((unsafe { CNC_KindOf_7((*obj).RTTI) }) == (kind)) && (((*obj).ID) == (val)) {
                    return (obj);
                }
            }
            i.postfix_inc();
        }
    }
    if ((kind) == (KindType_KIND_ANIMATION as i32)) {
        if ((val) >= (1))
            && ((val) <= (*std::cell::LazyCell::force_mut(&mut *&raw mut ANIM_POOL_SLOTS_129)))
        {
            return ((*std::cell::LazyCell::force_mut(&mut *&raw mut AnimStorage_130))
                [((val) - (1)) as usize]
                .as_mut_ptr() as *mut ObjectClass);
        }
        return std::ptr::null_mut();
    }
    return std::ptr::null_mut();
}
pub unsafe fn As_Object_104(mut target: u16, mut check_active: bool) -> *mut ObjectClass {
    let mut object: *mut ObjectClass = (unsafe { Registry_Find_140(target) });
    if ((check_active) && (!((object).is_null()))) && (!((*object).IsActive != 0)) {
        object = std::ptr::null_mut();
    }
    return (object);
}
pub unsafe fn Target_Legal_103(mut target: u16) -> bool {
    if ((target as i32) == ((0_u16) as i32)) {
        return (false);
    }
    let mut obj: *mut ObjectClass = (unsafe { As_Object_104(target, false) });
    if !(obj).is_null() {
        return (((*obj).IsActive as i32) != (0));
    }
    return (true);
}
pub unsafe fn As_Coord_68(mut target: u16) -> u32 {
    if (unsafe { Target_Legal_103(target) }) {
        if (unsafe { Is_Target_Cell_11(target) }) {
            return (unsafe { Cell_Coord_27(((unsafe { Target_Value_10(target) }) as i16)) });
        }
        let mut obj: *mut ObjectClass = (unsafe { As_Object_104(target, true) });
        if !((obj).is_null()) {
            return (unsafe { ObjectClass::Target_Coord(&raw const (*(obj).cast_const())) });
        }
    }
    return (0_u32);
}
pub unsafe fn As_Target_141(mut cell: i16) -> u16 {
    return (unsafe { Build_Target_8((KindType_KIND_CELL as i32), (cell as i32)) });
}
pub unsafe fn As_Target_142(mut coord: u32) -> u16 {
    return (unsafe {
        Build_Target_8(
            (KindType_KIND_CELL as i32),
            ((unsafe { Coord_Cell_41(coord) }) as i32),
        )
    });
}
pub unsafe fn CC_Draw_Shape_118(
    mut object: *const ObjectClass,
    mut shapefile: *const ::libc::c_void,
    mut shapenum: i32,
    mut x: i32,
    mut y: i32,
    mut window: WindowNumberType,
    mut flags: i32,
    mut fadingdata: *const ::libc::c_void,
    mut ghostdata: *const ::libc::c_void,
    mut virtualscale: i32,
    mut width: i32,
    mut height: i32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeCalls_74)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastObj_83)) = object;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastShape_80)) = shapefile;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastNum_77)) = shapenum;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastX_75)) = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastY_76)) = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastWindow_78)) = (window as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastFlags_79)) = flags;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastFading_81)) = fadingdata;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawShapeLastGhost_82)) = ghostdata;
}
pub unsafe fn Explosion_Damage_123(
    mut coord: u32,
    mut strength: i32,
    mut source: *mut TechnoClass,
    mut warhead: WarheadType,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ExplosionCalls_84)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ExplosionLastCoord_85)) = coord;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ExplosionLastStrength_86)) = strength;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ExplosionLastSource_88)) = source;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ExplosionLastWarhead_87)) = warhead;
    if !((*std::cell::LazyCell::force_mut(&mut *&raw mut ExplosionVictim_128)).is_null()) {
        (*((*std::cell::LazyCell::force_mut(&mut *&raw mut ExplosionVictim_128))
            as *mut ObjectClass))
            .IsActive = (false as u32);
    }
}
pub unsafe fn BulletStub_SetExplosionVictim_143(mut victim: *mut ::libc::c_void) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ExplosionVictim_128)) = victim;
}
pub static mut GameSpeed_98: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Options_100: std::cell::LazyCell<OptionsClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: OptionsClass = <OptionsClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut CNC_Houses_144: std::cell::LazyCell<[HouseClass; 10]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 10, _>(|_| {
            let mut __v: HouseClass = <HouseClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
impl HouseClass {
    pub unsafe fn As_Pointer(mut house: HousesType) -> *mut HouseClass {
        if ((house as i32) < (0)) || ((house as i32) >= (10)) {
            return std::ptr::null_mut();
        }
        return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_144))
            [(house as i32) as usize] as *mut HouseClass);
    }
}
pub static mut SoundEffectCalls_145: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SoundLastSound_146: std::cell::LazyCell<VocType> =
    std::cell::LazyCell::new(|| unsafe { VocType_VOC_NONE });
pub static mut SoundLastCoord_147: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub unsafe fn Sound_Effect_121(mut sound: VocType, mut coord: u32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SoundEffectCalls_145)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SoundLastSound_146)) = sound;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SoundLastCoord_147)) = coord;
}
pub static mut BuildFrameCountCalls_148: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut BuildFrameCountFixture_149: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn Get_Build_Frame_Count_102(mut shape: *const ::libc::c_void) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildFrameCountCalls_148)).postfix_inc();
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildFrameCountFixture_149));
}
pub static mut BuildFrameHeightCalls_150: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut BuildFrameHeightFixture_151: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn Get_Build_Frame_Height_117(mut shape: *const ::libc::c_void) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildFrameHeightCalls_150)).postfix_inc();
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildFrameHeightFixture_151));
}
pub static mut FileTimeCalls_152: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut FileTimeLowFixture_153: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut FileTimeHighFixture_154: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub unsafe fn GetSystemTimeAsFileTime_119(mut ft: *mut FILETIME) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FileTimeCalls_152)).postfix_inc();
    (*ft).dwLowDateTime = (*std::cell::LazyCell::force_mut(&mut *&raw mut FileTimeLowFixture_153));
    (*ft).dwHighDateTime =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FileTimeHighFixture_154));
}
pub static mut SMUDGE_POOL_SLOTS_155: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 256 });
pub static mut SmudgeStorage_156: std::cell::LazyCell<[[u8; 8]; 256]> =
    std::cell::LazyCell::new(|| unsafe { [[0_u8; 8]; 256] });
pub static mut SmudgeSlotUsed_157: std::cell::LazyCell<[bool; 256]> =
    std::cell::LazyCell::new(|| unsafe { [false; 256] });
pub static mut AllocateCalls_93: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut FreeCalls_94: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CtorCalls_95: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut LastType_96: std::cell::LazyCell<SmudgeType> =
    std::cell::LazyCell::new(|| unsafe { SmudgeType_SMUDGE_NONE });
pub static mut LastCoord_97: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
impl SmudgeClass {}
impl SmudgeClass {
    pub unsafe fn operator_new(mut _a0: usize) -> *mut ::libc::c_void {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut AllocateCalls_93)).postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*std::cell::LazyCell::force_mut(&mut *&raw mut SMUDGE_POOL_SLOTS_155)))
            {
                'for_body: {
                    if !((*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeSlotUsed_157))
                        [(i) as usize])
                    {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeSlotUsed_157))
                            [(i) as usize] = true;
                        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeStorage_156))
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FreeCalls_94)).postfix_inc();
        if (ptr).is_null() {
            return;
        }
        let mut raw_: *const u8 = (ptr as *const u8);
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*std::cell::LazyCell::force_mut(&mut *&raw mut SMUDGE_POOL_SLOTS_155)))
            {
                'for_body: {
                    if ((raw_)
                        == (((*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeStorage_156))
                            [(i) as usize]
                            .as_mut_ptr())
                        .cast_const()))
                    {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeSlotUsed_157))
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut AllocateCalls_93)) = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FreeCalls_94)) = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CtorCalls_95)) = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LastType_96)) = SmudgeType_SMUDGE_NONE;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LastCoord_97)) = 0_u32;
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*std::cell::LazyCell::force_mut(&mut *&raw mut SMUDGE_POOL_SLOTS_155)))
            {
                'for_body: {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeSlotUsed_157))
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
                < (*std::cell::LazyCell::force_mut(&mut *&raw mut SMUDGE_POOL_SLOTS_155)))
            {
                'for_body: {
                    if (*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeSlotUsed_157))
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
pub static mut ShakeScreenCalls_158: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ShakeScreenLast_159: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn Shake_The_Screen_124(mut intensity: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ShakeScreenCalls_158)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ShakeScreenLast_159)) = intensity;
}
impl AnimClass {
    unsafe fn Code_Pointers(&mut self) {}
}
impl AnimClass {
    unsafe fn Decode_Pointers(&mut self) {}
}
unsafe impl ObjectClass for AnimClass {
    unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_ANIM;
    }
    unsafe fn Owner(&self) -> HousesType {
        return self.OwnerHouse;
    }
    unsafe fn Set_Owner(&mut self, owner: HousesType) {
        self.OwnerHouse = owner;
        if !((self.VirtualAnim).is_null()) {
            (unsafe { (*self.VirtualAnim).Set_Owner(owner) });
        }
    }
    unsafe fn Can_Place_Here(&self, _a0: u32) -> bool {
        return true;
    }
    unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        if (unsafe { ObjectClass::Mark((self as *mut AnimClass), mark) }) {
            (unsafe {
                let _cell: i16 = (unsafe { Coord_Cell_41((unsafe { self.Center_Coord() })) });
                let _list: *const i16 = (unsafe { self.Overlap_List() });
                MapClass::Refresh_Cells(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_70)),
                    _cell,
                    _list,
                )
            });
            return (true);
        }
        return (false);
    }
    unsafe fn Render(&mut self, forced: bool) -> bool {
        if (self.Delay != 0) {
            return (false);
        }
        self.IsToDisplay = (true as u32);
        return (unsafe { ObjectClass::Render((self as *mut AnimClass), forced) });
    }
    unsafe fn Center_Coord(&self) -> u32 {
        if !(self.Object).is_null() {
            return (unsafe {
                let _coord1: u32 = self.Coord;
                let _coord2: u32 = (unsafe {
                    ObjectClass::Center_Coord(&raw const (*(self.Object).cast_const()))
                });
                Coord_Add_31(_coord1, _coord2)
            });
        }
        return (self.Coord);
    }
    unsafe fn Sort_Y(&self) -> u32 {
        if !(self.Object).is_null() {
            return (unsafe {
                Coord_Add_31(
                    (unsafe { ObjectClass::Sort_Y(&raw const (*(self.Object).cast_const())) }),
                    65536_u32,
                )
            });
        }
        if (unsafe { Target_Legal_103(self.SortTarget) }) {
            let obj: *mut ObjectClass = (unsafe { As_Object_104(self.SortTarget, true) });
            if (!(obj).is_null()) && ((*obj).IsActive != 0) {
                return (unsafe {
                    Coord_Add_31(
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
                Coord_Add_31(
                    (unsafe { self.Center_Coord() }),
                    (unsafe { XYP_COORD_24(0, -24_i32) }),
                )
            });
        }
        if (((unsafe { AnimClass::to_AnimType(&raw const (*(self as *const AnimClass))) }) as i32)
            == (AnimType_ANIM_LZ_SMOKE as i32))
        {
            return (unsafe {
                Coord_Add_31(
                    (unsafe { self.Center_Coord() }),
                    (unsafe { XYP_COORD_24(0, 14) }),
                )
            });
        }
        return (self.Coord);
    }
    unsafe fn In_Which_Layer(&self) -> LayerType {
        if (!(self.Object).is_null()) || ((*self.Class).IsGroundLayer != 0) {
            return (LayerType_LAYER_GROUND);
        }
        return (LayerType_LAYER_AIR);
    }
    unsafe fn Class_Of(&self) -> *const ObjectTypeClass {
        return &(*self.Class);
    }
    unsafe fn Occupy_List(&self) -> *const i16 {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut _simple_105)).as_mut_ptr())
            .cast_const();
    }
    unsafe fn Overlap_List(&self) -> *const i16 {
        'switch: {
            match { ((*self.Class).Type as i32) } {
                __v if __v == (AnimType_ANIM_CHEM_N as i32)
                    || __v == (AnimType_ANIM_FLAME_N as i32) =>
                {
                    return (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlapN_106)).as_ptr();
                }
                __v if __v == (AnimType_ANIM_CHEM_NW as i32)
                    || __v == (AnimType_ANIM_FLAME_NW as i32) =>
                {
                    return (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlapNW_107))
                        .as_ptr();
                }
                __v if __v == (AnimType_ANIM_CHEM_W as i32)
                    || __v == (AnimType_ANIM_FLAME_W as i32) =>
                {
                    return (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlapW_108)).as_ptr();
                }
                __v if __v == (AnimType_ANIM_CHEM_SW as i32)
                    || __v == (AnimType_ANIM_FLAME_SW as i32) =>
                {
                    return (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlapSW_109))
                        .as_ptr();
                }
                __v if __v == (AnimType_ANIM_CHEM_S as i32)
                    || __v == (AnimType_ANIM_FLAME_S as i32) =>
                {
                    return (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlapS_110)).as_ptr();
                }
                __v if __v == (AnimType_ANIM_CHEM_SE as i32)
                    || __v == (AnimType_ANIM_FLAME_SE as i32) =>
                {
                    return (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlapSE_111))
                        .as_ptr();
                }
                __v if __v == (AnimType_ANIM_CHEM_E as i32)
                    || __v == (AnimType_ANIM_FLAME_E as i32) =>
                {
                    return (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlapE_112)).as_ptr();
                }
                __v if __v == (AnimType_ANIM_CHEM_NE as i32)
                    || __v == (AnimType_ANIM_FLAME_NE as i32) =>
                {
                    return (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlapNE_113))
                        .as_ptr();
                }
                __v if __v == (AnimType_ANIM_ION_CANNON as i32) => {
                    return (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlapIon_114))
                        .as_ptr();
                }
                __v if __v == (AnimType_ANIM_ATOM_BLAST as i32) => {
                    return (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlapAtom_115))
                        .as_ptr();
                }
                __v if __v == (AnimType_ANIM_FLAG as i32) => {
                    return (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlapFlag_116))
                        .as_ptr();
                }
                _ => {
                    break 'switch;
                }
            }
        };
        return (unsafe {
            let _coord: u32 = (unsafe { self.Center_Coord() });
            let _maxsize: i32 = (*self.Class).Size;
            Coord_Spillage_List_58(_coord, _maxsize)
        });
    }
    unsafe fn Draw_It(&mut self, x: i32, y: i32, window: WindowNumberType) {
        let render_legacy: bool = (!(self.IsInvisible != 0))
            && ((((*self.Class).VirtualAnim as i32) == (AnimType_ANIM_NONE as i32))
                || ((window as i32) != (WindowNumberType_WINDOW_VIRTUAL as i32)));
        let render_virtual: bool = (!((self.VirtualAnim).is_null()))
            && ((window as i32) == (WindowNumberType_WINDOW_VIRTUAL as i32));
        if render_legacy {
            let shapefile: *const ::libc::c_void =
                (unsafe { ObjectTypeClass::Get_Image_Data(&raw const (*self.Class)) });
            if !(shapefile).is_null() {
                let transtable: *const ::libc::c_void = std::ptr::null();
                let shapenum: i32 = (((*self.Class).Start)
                    + (unsafe { StageClass::Fetch_Stage((self as *mut AnimClass)) }));
                let remap: *const ::libc::c_void = std::ptr::null();
                let flags: i32 = ((32) | (16));
                let width: i32 = 0;
                let height: i32 = 0;
                'switch: {
                    match { ((*self.Class).Type as i32) } {
                        __v if __v == (AnimType_ANIM_ION_CANNON as i32) => {
                            if ((window as i32) != (WindowNumberType_WINDOW_VIRTUAL as i32)) {
                                y -= ((unsafe { Get_Build_Frame_Height_117(shapefile) }) >> (1));
                            } else {
                                flags = ((flags) | (64));
                            }
                            y += 12;
                            break 'switch;
                        }
                        __v if __v == (AnimType_ANIM_RAPT_DIE as i32)
                            || __v == (AnimType_ANIM_STEG_DIE as i32)
                            || __v == (AnimType_ANIM_TREX_DIE as i32)
                            || __v == (AnimType_ANIM_TRIC_DIE as i32)
                            || __v == (AnimType_ANIM_ATOM_BLAST as i32) =>
                        {
                            transtable =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_70)).UnitShadow;
                            break 'switch;
                        }
                        __v if __v == (AnimType_ANIM_FLAG as i32) => {
                            x += (((24) / (2)) - (2));
                            y += ((((3) * (24)) / (4))
                                - (unsafe { Get_Build_Frame_Height_117(shapefile) }));
                            transtable =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_70)).UnitShadow;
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
                if (!(!(transtable).is_null())) && ((*self.Class).IsWhiteTrans != 0) {
                    transtable = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_70))
                        .WhiteTranslucentTable;
                }
                if (!(!(transtable).is_null())) && ((*self.Class).IsTranslucent != 0) {
                    transtable =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_70)).TranslucentTable;
                }
                if (self.IsAlternate != 0) {
                    flags = ((flags) | (256));
                    if ((self.OwnerHouse as i32) != (HousesType_HOUSE_NONE as i32)) {
                        remap = (unsafe {
                            HouseClass::Remap_Table(
                                &raw const (*(unsafe { HouseClass::As_Pointer(self.OwnerHouse) })
                                    .cast_const()),
                                false,
                                false,
                            )
                        });
                    } else {
                        remap = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_70))
                            .RemapTables[(HousesType_HOUSE_GOOD) as usize]
                            [(0) as usize];
                    }
                }
                if !(transtable).is_null() {
                    flags = ((flags) | (4096));
                }
                if ((window as i32) == (WindowNumberType_WINDOW_VIRTUAL as i32))
                    || ((unsafe { StageClass::Fetch_Stage((self as *mut AnimClass)) })
                        < ((*self.Class).Stages))
                {
                    (unsafe {
                        let _object: *const ObjectClass = (self as *mut AnimClass);
                        let _virtualscale: i32 = (*self.Class).VirtualScale;
                        CC_Draw_Shape_118(
                            _object,
                            shapefile,
                            shapenum,
                            x,
                            y,
                            window,
                            flags,
                            remap,
                            transtable,
                            _virtualscale,
                            width,
                            height,
                        )
                    });
                }
            }
        }
        if render_virtual {
            (unsafe { AnimClass::Make_Visible(&raw mut (*self.VirtualAnim)) });
            (unsafe { (*self.VirtualAnim).Draw_It(x, y, window) });
            (unsafe { AnimClass::Make_Invisible(&raw mut (*self.VirtualAnim)) });
        }
    }
    unsafe fn AI(&mut self) {
        if (!(self.Delay != 0)) && ((*self.Class).IsGroundLayer != 0) {
            (unsafe {
                let _cell: i16 = (unsafe { Coord_Cell_41((unsafe { self.Center_Coord() })) });
                let _list: *const i16 = (unsafe { self.Overlap_List() });
                MapClass::Refresh_Cells(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_70)),
                    _cell,
                    _list,
                )
            });
        }
        if (((*self.Class).Type as i32) == (AnimType_ANIM_LZ_SMOKE as i32))
            && (unsafe {
                CellClass::Cell_Building(
                    &raw const (*(unsafe {
                        MapClass::operator_index_4(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_70)),
                            (unsafe { Coord_Cell_41((unsafe { self.Center_Coord() })) }),
                        )
                    })),
                )
            })
        {
            self.IsToDelete = (true as u32);
        }
        if ((self.KillTime) > (0_u64)) {
            let ft: FILETIME = <FILETIME>::default();
            (unsafe { GetSystemTimeAsFileTime_119((&mut ft as *mut FILETIME)) });
            let now: u64 =
                (ft.dwLowDateTime as u64).wrapping_add(((ft.dwHighDateTime as u64) << (32_u64)));
            if ((now) >= (self.KillTime)) {
                self.IsToDelete = (true as u32);
            }
        }
        if (self.IsToDelete != 0) {
            (unsafe { AbstractClass::Delete_This((self as *mut AnimClass)) });
            return;
        }
        if (self.IsBrandNew != 0) {
            self.IsBrandNew = (false as u32);
            return;
        }
        if (((*self.Class).Stages) == (-1_i32)) {
            (*(&raw const (*self.Class).Stages).cast_mut()) = (unsafe {
                Get_Build_Frame_Count_102(
                    (unsafe { ObjectTypeClass::Get_Image_Data(&raw const (*self.Class)) }),
                )
            });
        }
        if (((*self.Class).LoopEnd) == (-1_i32)) {
            (*(&raw const (*self.Class).LoopEnd).cast_mut()) = (*self.Class).Stages;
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
                if ((!(self.Object).is_null()) && ((*self.Class).Damage != 0))
                    && ((stage) < ((*self.Class).Stages))
                {
                    let accum: u32 = (self.Accum as u32);
                    accum = (accum).wrapping_add((*self.Class).Damage);
                    if ((accum) > (255_u32)) {
                        let damage: i32 = (((accum) >> (8)) as i32);
                        if (((unsafe {
                            ObjectClass::Take_Damage(
                                &raw mut (*self.Object),
                                damage,
                                0,
                                WarheadType_WARHEAD_FIRE,
                                std::ptr::null_mut(),
                            )
                        }) as i32)
                            == (ResultType_RESULT_DESTROYED as i32))
                        {
                            if !((self.VirtualAnim).is_null()) {
                                (unsafe {
                                    AbstractClass::Delete_This(&raw mut (*self.VirtualAnim))
                                });
                            }
                            (unsafe { AbstractClass::Delete_This((self as *mut AnimClass)) });
                            return;
                        }
                    }
                    self.Accum = (((accum) & (255_u32)) as u8);
                }
                if ((((*self.Class).Start) + (stage)) == ((*self.Class).Biggest)) {
                    (unsafe { AnimClass::Middle((self as *mut AnimClass)) });
                }
                if (((self.Loops as i32) <= (1)) && ((stage) >= ((*self.Class).Stages)))
                    || (((self.Loops as i32) > (1))
                        && ((stage) >= (((*self.Class).LoopEnd) - ((*self.Class).Start))))
                {
                    if ((self.Loops as i32) > (0)) {
                        self.Loops.postfix_dec();
                    }
                    if ((self.Loops as i32) != (0)) {
                        (unsafe {
                            let _stage: i32 = (*self.Class).LoopStart;
                            StageClass::Set_Stage((self as *mut AnimClass), _stage)
                        });
                    } else {
                        if (((*self.Class).VirtualAnim as i32) != (AnimType_ANIM_NONE as i32)) {
                            (unsafe { AnimClass::Make_Invisible((self as *mut AnimClass)) });
                            if (self.VirtualAnim).is_null() {
                                if (((*self.Class).ChainTo as i32) != (AnimType_ANIM_NONE as i32)) {
                                    (unsafe { AnimClass::Chain((self as *mut AnimClass)) });
                                } else {
                                    (unsafe {
                                        AbstractClass::Delete_This((self as *mut AnimClass))
                                    });
                                }
                            }
                        } else {
                            if (((*self.Class).VirtualStages) < (0))
                                || ((stage) >= ((*self.Class).VirtualStages))
                            {
                                if (((*self.Class).ChainTo as i32) != (AnimType_ANIM_NONE as i32)) {
                                    (unsafe { AnimClass::Chain((self as *mut AnimClass)) });
                                } else {
                                    (unsafe {
                                        AbstractClass::Delete_This((self as *mut AnimClass))
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    unsafe fn As_Target(&self) -> u16 {
        return (unsafe {
            Build_Target_8(
                (KindType_KIND_ANIMATION as i32),
                (unsafe {
                    AnimPoolClass::ID(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_92)),
                        (self as *const AnimClass),
                    )
                }),
            )
        });
    }
    unsafe fn Detach(&mut self, target: u16, all: bool) {
        if all {
            if (!(self.VirtualAnim).is_null())
                && (((unsafe { (*(self.VirtualAnim).cast_const()).As_Target() }) as i32)
                    == (target as i32))
            {
                self.VirtualAnim = std::ptr::null_mut();
                if (self.IsInvisible != 0) {
                    self.IsToDelete = (true as u32);
                }
            }
            if (!(self.Object).is_null())
                && (((unsafe { AbstractClass::As_Target(&raw const (*self.Object)) }) as i32)
                    == (target as i32))
            {
                (unsafe {
                    let _object: *const ObjectClass = (self as *mut AnimClass);
                    let _layer: LayerType = (unsafe { self.In_Which_Layer() });
                    MapClass::Remove(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_70)),
                        _object,
                        _layer,
                    )
                });
                self.Object = std::ptr::null_mut();
                self.IsToDelete = (true as u32);
            }
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Facing32Table_33);
    std::cell::LazyCell::force(&*&raw const Pixel2Lepton_57);
    std::cell::LazyCell::force(&*&raw const VTable_101);
    std::cell::LazyCell::force(&*&raw const Session_1);
    std::cell::LazyCell::force(&*&raw const Frame_63);
    std::cell::LazyCell::force(&*&raw const GameActive_64);
    std::cell::LazyCell::force(&*&raw const ScenarioInit_65);
    std::cell::LazyCell::force(&*&raw const RandomPickCalls_43);
    std::cell::LazyCell::force(&*&raw const GameToPlay_0);
    std::cell::LazyCell::force(&*&raw const WhitePaletteStorage_125);
    std::cell::LazyCell::force(&*&raw const GamePaletteStorage_126);
    std::cell::LazyCell::force(&*&raw const WhitePalette_72);
    std::cell::LazyCell::force(&*&raw const GamePalette_73);
    std::cell::LazyCell::force(&*&raw const FadeCalls_89);
    std::cell::LazyCell::force(&*&raw const FadeLastPalette_90);
    std::cell::LazyCell::force(&*&raw const FadeLastTicks_91);
    std::cell::LazyCell::force(&*&raw const PlayerPtr_66);
    std::cell::LazyCell::force(&*&raw const Map_70);
    std::cell::LazyCell::force(&*&raw const Logic_71);
    std::cell::LazyCell::force(&*&raw const StubMapCells_69);
    std::cell::LazyCell::force(&*&raw const DrawShapeCalls_74);
    std::cell::LazyCell::force(&*&raw const DrawShapeLastX_75);
    std::cell::LazyCell::force(&*&raw const DrawShapeLastY_76);
    std::cell::LazyCell::force(&*&raw const DrawShapeLastNum_77);
    std::cell::LazyCell::force(&*&raw const DrawShapeLastWindow_78);
    std::cell::LazyCell::force(&*&raw const DrawShapeLastFlags_79);
    std::cell::LazyCell::force(&*&raw const DrawShapeLastShape_80);
    std::cell::LazyCell::force(&*&raw const DrawShapeLastFading_81);
    std::cell::LazyCell::force(&*&raw const DrawShapeLastGhost_82);
    std::cell::LazyCell::force(&*&raw const DrawShapeLastObj_83);
    std::cell::LazyCell::force(&*&raw const ExplosionCalls_84);
    std::cell::LazyCell::force(&*&raw const ExplosionLastCoord_85);
    std::cell::LazyCell::force(&*&raw const ExplosionLastStrength_86);
    std::cell::LazyCell::force(&*&raw const ExplosionLastWarhead_87);
    std::cell::LazyCell::force(&*&raw const ExplosionLastSource_88);
    std::cell::LazyCell::force(&*&raw const ShortenCalls_127);
    std::cell::LazyCell::force(&*&raw const ExplosionVictim_128);
    std::cell::LazyCell::force(&*&raw const ANIM_POOL_SLOTS_129);
    std::cell::LazyCell::force(&*&raw const AnimStorage_130);
    std::cell::LazyCell::force(&*&raw const AnimSlotUsed_131);
    std::cell::LazyCell::force(&*&raw const AnimTypeSlots_133);
    std::cell::LazyCell::force(&*&raw const FixtureRegistry_134);
    std::cell::LazyCell::force(&*&raw const FixtureRegistryCount_135);
    std::cell::LazyCell::force(&*&raw const Anims_92);
    std::cell::LazyCell::force(&*&raw const GameSpeed_98);
    std::cell::LazyCell::force(&*&raw const Options_100);
    std::cell::LazyCell::force(&*&raw const CNC_Houses_144);
    std::cell::LazyCell::force(&*&raw const SoundEffectCalls_145);
    std::cell::LazyCell::force(&*&raw const SoundLastSound_146);
    std::cell::LazyCell::force(&*&raw const SoundLastCoord_147);
    std::cell::LazyCell::force(&*&raw const BuildFrameCountCalls_148);
    std::cell::LazyCell::force(&*&raw const BuildFrameCountFixture_149);
    std::cell::LazyCell::force(&*&raw const BuildFrameHeightCalls_150);
    std::cell::LazyCell::force(&*&raw const BuildFrameHeightFixture_151);
    std::cell::LazyCell::force(&*&raw const FileTimeCalls_152);
    std::cell::LazyCell::force(&*&raw const FileTimeLowFixture_153);
    std::cell::LazyCell::force(&*&raw const FileTimeHighFixture_154);
    std::cell::LazyCell::force(&*&raw const SMUDGE_POOL_SLOTS_155);
    std::cell::LazyCell::force(&*&raw const SmudgeStorage_156);
    std::cell::LazyCell::force(&*&raw const SmudgeSlotUsed_157);
    std::cell::LazyCell::force(&*&raw const AllocateCalls_93);
    std::cell::LazyCell::force(&*&raw const FreeCalls_94);
    std::cell::LazyCell::force(&*&raw const CtorCalls_95);
    std::cell::LazyCell::force(&*&raw const LastType_96);
    std::cell::LazyCell::force(&*&raw const LastCoord_97);
    std::cell::LazyCell::force(&*&raw const ShakeScreenCalls_158);
    std::cell::LazyCell::force(&*&raw const ShakeScreenLast_159);
}
