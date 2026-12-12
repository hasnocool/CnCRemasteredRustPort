use std::ffi::{c_char, c_void};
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
pub type WarheadType = c_char;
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
pub type AnimType = c_char;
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
pub unsafe fn operator_add_2(mut f1: FacingType, mut f2: FacingType) -> FacingType {
    return ((((f1 as i32) + (f2 as i32)) & (7)) as FacingType);
}
pub unsafe fn operator_add_3(mut f1: FacingType, mut f2: i32) -> FacingType {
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
pub struct anon_4 {
    pub Lepton: u8,
    pub Cell: u8,
}
#[repr(C)]
#[derive(Copy, Clone)]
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
#[derive(Copy, Clone, Default)]
pub struct anon_5 {
    pub X: LEPTON_COMPOSITE,
    pub Y: LEPTON_COMPOSITE,
}
#[repr(C)]
#[derive(Copy, Clone)]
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
#[derive(Copy, Clone, Default)]
pub struct anon_6 {
    pub X: u32,
    pub Y: u32,
}
#[repr(C)]
#[derive(Copy, Clone)]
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
pub unsafe fn stricmp_17(mut a: *const c_char, mut b: *const c_char) -> i32 {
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Facing32Table_33_SyncCell<T>(T);
impl<T> std::ops::Deref for Facing32Table_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Facing32Table_33_SyncCell<T> {}
unsafe impl<T> Send for Facing32Table_33_SyncCell<T> {}

pub unsafe fn __static_init_Facing32Table_33() -> Facing32Table_33_SyncCell<[u8; 256]> {
    Facing32Table_33_SyncCell(unsafe {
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
pub static Facing32Table_33: std::sync::OnceLock<Facing32Table_33_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Facing32Table_33_get() -> &'static [u8; 256] {
    &Facing32Table_33.get_or_init(|| unsafe { __static_init_Facing32Table_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Facing32Table_33_get_mut() -> &'static mut [u8; 256] {
    let cell = Facing32Table_33.get_or_init(|| unsafe { __static_init_Facing32Table_33() });
    &mut (*(cell as *const Facing32Table_33_SyncCell<[u8; 256]> as *mut Facing32Table_33_SyncCell<[u8; 256]>)).0
}
pub unsafe fn Dir_To_32_34(mut facing: u8) -> i32 {
    return ((*Facing32Table_33_get_mut())[(facing) as usize]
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
    (*RandomPickCalls_43_get_mut()).postfix_inc();
    return (low);
}
pub unsafe fn Random_Pick_45(mut low: SmudgeType, mut high: SmudgeType) -> SmudgeType {
    (*RandomPickCalls_43_get_mut()).postfix_inc();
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
pub unsafe fn Move_Point_48(mut x: *mut i16, mut y: *mut i16, mut dir: u8, mut distance: u16) {
    distance = distance;
    {
        let mut __tmp_0 = (unsafe {
            calcx_46(
                ((*(*_cos_table_51_get_mut())
                    .offset((dir) as isize)) as i16),
                (distance as i16),
            )
        });
        (*x) = (((*x) as i32) + __tmp_0) as i16
    };
    {
        let mut __tmp_1 = (unsafe {
            calcy_47(
                ((*(*_sin_table_52_get_mut())
                    .offset((dir) as isize)) as i16),
                (distance as i16),
            )
        });
        (*y) = (((*y) as i32) + __tmp_1) as i16
    };
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CosTable_49_SyncCell<T>(T);
impl<T> std::ops::Deref for CosTable_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CosTable_49_SyncCell<T> {}
unsafe impl<T> Send for CosTable_49_SyncCell<T> {}

pub unsafe fn __static_init_CosTable_49() -> CosTable_49_SyncCell<[u8; 256]> {
    CosTable_49_SyncCell(unsafe {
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
pub static CosTable_49: std::sync::OnceLock<CosTable_49_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CosTable_49_get() -> &'static [u8; 256] {
    &CosTable_49.get_or_init(|| unsafe { __static_init_CosTable_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CosTable_49_get_mut() -> &'static mut [u8; 256] {
    let cell = CosTable_49.get_or_init(|| unsafe { __static_init_CosTable_49() });
    &mut (*(cell as *const CosTable_49_SyncCell<[u8; 256]> as *mut CosTable_49_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SinTable_50_SyncCell<T>(T);
impl<T> std::ops::Deref for SinTable_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SinTable_50_SyncCell<T> {}
unsafe impl<T> Send for SinTable_50_SyncCell<T> {}

pub unsafe fn __static_init_SinTable_50() -> SinTable_50_SyncCell<[u8; 256]> {
    SinTable_50_SyncCell(unsafe {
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
pub static SinTable_50: std::sync::OnceLock<SinTable_50_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SinTable_50_get() -> &'static [u8; 256] {
    &SinTable_50.get_or_init(|| unsafe { __static_init_SinTable_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SinTable_50_get_mut() -> &'static mut [u8; 256] {
    let cell = SinTable_50.get_or_init(|| unsafe { __static_init_SinTable_50() });
    &mut (*(cell as *const SinTable_50_SyncCell<[u8; 256]> as *mut SinTable_50_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _cos_table_51_SyncCell<T>(T);
impl<T> std::ops::Deref for _cos_table_51_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _cos_table_51_SyncCell<T> {}
unsafe impl<T> Send for _cos_table_51_SyncCell<T> {}

pub unsafe fn __static_init__cos_table_51() -> _cos_table_51_SyncCell<*const c_char> {
    _cos_table_51_SyncCell(unsafe {
        ((&(*CosTable_49_get_mut())[(0) as usize] as *const u8)
            as *const u8 as *mut c_char)
            .cast_const()

    })
}

/// The static, initialised exactly once.
pub static _cos_table_51: std::sync::OnceLock<_cos_table_51_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _cos_table_51_get() -> &'static *const c_char {
    &_cos_table_51.get_or_init(|| unsafe { __static_init__cos_table_51() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _cos_table_51_get_mut() -> &'static mut *const c_char {
    let cell = _cos_table_51.get_or_init(|| unsafe { __static_init__cos_table_51() });
    &mut (*(cell as *const _cos_table_51_SyncCell<*const c_char> as *mut _cos_table_51_SyncCell<*const c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _sin_table_52_SyncCell<T>(T);
impl<T> std::ops::Deref for _sin_table_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _sin_table_52_SyncCell<T> {}
unsafe impl<T> Send for _sin_table_52_SyncCell<T> {}

pub unsafe fn __static_init__sin_table_52() -> _sin_table_52_SyncCell<*const c_char> {
    _sin_table_52_SyncCell(unsafe {
        ((&(*SinTable_50_get_mut())[(0) as usize] as *const u8)
            as *const u8 as *mut c_char)
            .cast_const()

    })
}

/// The static, initialised exactly once.
pub static _sin_table_52: std::sync::OnceLock<_sin_table_52_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _sin_table_52_get() -> &'static *const c_char {
    &_sin_table_52.get_or_init(|| unsafe { __static_init__sin_table_52() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _sin_table_52_get_mut() -> &'static mut *const c_char {
    let cell = _sin_table_52.get_or_init(|| unsafe { __static_init__sin_table_52() });
    &mut (*(cell as *const _sin_table_52_SyncCell<*const c_char> as *mut _sin_table_52_SyncCell<*const c_char>)).0
}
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Pixel2Lepton_57_SyncCell<T>(T);
impl<T> std::ops::Deref for Pixel2Lepton_57_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Pixel2Lepton_57_SyncCell<T> {}
unsafe impl<T> Send for Pixel2Lepton_57_SyncCell<T> {}

pub unsafe fn __static_init_Pixel2Lepton_57() -> Pixel2Lepton_57_SyncCell<[u8; 24]> {
    Pixel2Lepton_57_SyncCell(unsafe {
        [
            0_u8, 11_u8, 21_u8, 32_u8, 43_u8, 53_u8, 64_u8, 75_u8, 85_u8, 96_u8, 107_u8, 117_u8,
            128_u8, 139_u8, 149_u8, 160_u8, 171_u8, 181_u8, 192_u8, 203_u8, 213_u8, 224_u8, 235_u8,
            245_u8,
        ]

    })
}

/// The static, initialised exactly once.
pub static Pixel2Lepton_57: std::sync::OnceLock<Pixel2Lepton_57_SyncCell<[u8; 24]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Pixel2Lepton_57_get() -> &'static [u8; 24] {
    &Pixel2Lepton_57.get_or_init(|| unsafe { __static_init_Pixel2Lepton_57() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Pixel2Lepton_57_get_mut() -> &'static mut [u8; 24] {
    let cell = Pixel2Lepton_57.get_or_init(|| unsafe { __static_init_Pixel2Lepton_57() });
    &mut (*(cell as *const Pixel2Lepton_57_SyncCell<[u8; 24]> as *mut Pixel2Lepton_57_SyncCell<[u8; 24]>)).0
}
pub unsafe fn Coord_Spillage_List_58(mut coord: u32, mut maxsize: i32) -> *const i16 {
    let mut index: i32 = 0;
    let mut x: i32 = 0_i32;
    let mut y: i32 = 0_i32;
    if ((maxsize) > ((24) * (2))) {
        return (&(*_gigundo_62_get_mut())[(0) as usize]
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
        (*_manual_60_get_mut())
            [(index.postfix_inc()) as usize] = 0_i16;
        if ((left) < (0)) {
            (*_manual_60_get_mut())
                [(index.postfix_inc()) as usize] = (-1_i32 as i16);
        }
        if ((right) >= (24)) {
            (*_manual_60_get_mut())
                [(index.postfix_inc()) as usize] = 1_i16;
        }
        if ((top) < (0)) {
            (*_manual_60_get_mut())
                [(index.postfix_inc()) as usize] = (-64_i32 as i16);
        }
        if ((bottom) >= (24)) {
            (*_manual_60_get_mut())
                [(index.postfix_inc()) as usize] = 64_i16;
        }
        if ((left) < (0)) && ((top) < (0)) {
            (*_manual_60_get_mut())
                [(index.postfix_inc()) as usize] = (-((64) + (1)) as i16);
        }
        if ((right) >= (24)) && ((bottom) >= (24)) {
            (*_manual_60_get_mut())
                [(index.postfix_inc()) as usize] = (((64) + (1)) as i16);
        }
        if ((left) < (0)) && ((bottom) >= (24)) {
            (*_manual_60_get_mut())
                [(index.postfix_inc()) as usize] = (((64) - (1)) as i16);
        }
        if ((right) >= (24)) && ((top) < (0)) {
            (*_manual_60_get_mut())
                [(index.postfix_inc()) as usize] = (-((64) - (1)) as i16);
        }
        (*_manual_60_get_mut())[(index) as usize] = 32767_i16;
        return (&mut (*_manual_60_get_mut())[(0) as usize]
            as *mut i16)
            .cast_const();
    }
    let mut posval: i32 = ((*Pixel2Lepton_57_get_mut())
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
    return (&(*_MoveSpillage_59_get_mut())
        [((*_SpillTable_61_get_mut())[(index) as usize])
            as usize][(0) as usize] as *const i16);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _MoveSpillage_59_SyncCell<T>(T);
impl<T> std::ops::Deref for _MoveSpillage_59_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _MoveSpillage_59_SyncCell<T> {}
unsafe impl<T> Send for _MoveSpillage_59_SyncCell<T> {}

pub unsafe fn __static_init__MoveSpillage_59() -> _MoveSpillage_59_SyncCell<[[i16; 5]; 9]> {
    _MoveSpillage_59_SyncCell(unsafe {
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

    })
}

/// The static, initialised exactly once.
pub static _MoveSpillage_59: std::sync::OnceLock<_MoveSpillage_59_SyncCell<[[i16; 5]; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _MoveSpillage_59_get() -> &'static [[i16; 5]; 9] {
    &_MoveSpillage_59.get_or_init(|| unsafe { __static_init__MoveSpillage_59() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _MoveSpillage_59_get_mut() -> &'static mut [[i16; 5]; 9] {
    let cell = _MoveSpillage_59.get_or_init(|| unsafe { __static_init__MoveSpillage_59() });
    &mut (*(cell as *const _MoveSpillage_59_SyncCell<[[i16; 5]; 9]> as *mut _MoveSpillage_59_SyncCell<[[i16; 5]; 9]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _manual_60_SyncCell<T>(T);
impl<T> std::ops::Deref for _manual_60_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _manual_60_SyncCell<T> {}
unsafe impl<T> Send for _manual_60_SyncCell<T> {}

pub unsafe fn __static_init__manual_60() -> _manual_60_SyncCell<[i16; 10]> {
    _manual_60_SyncCell(unsafe {  [0_i16; 10]
    })
}

/// The static, initialised exactly once.
pub static _manual_60: std::sync::OnceLock<_manual_60_SyncCell<[i16; 10]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _manual_60_get() -> &'static [i16; 10] {
    &_manual_60.get_or_init(|| unsafe { __static_init__manual_60() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _manual_60_get_mut() -> &'static mut [i16; 10] {
    let cell = _manual_60.get_or_init(|| unsafe { __static_init__manual_60() });
    &mut (*(cell as *const _manual_60_SyncCell<[i16; 10]> as *mut _manual_60_SyncCell<[i16; 10]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _SpillTable_61_SyncCell<T>(T);
impl<T> std::ops::Deref for _SpillTable_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _SpillTable_61_SyncCell<T> {}
unsafe impl<T> Send for _SpillTable_61_SyncCell<T> {}

pub unsafe fn __static_init__SpillTable_61() -> _SpillTable_61_SyncCell<[i8; 16]> {
    _SpillTable_61_SyncCell(unsafe {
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
pub static _SpillTable_61: std::sync::OnceLock<_SpillTable_61_SyncCell<[i8; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _SpillTable_61_get() -> &'static [i8; 16] {
    &_SpillTable_61.get_or_init(|| unsafe { __static_init__SpillTable_61() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _SpillTable_61_get_mut() -> &'static mut [i8; 16] {
    let cell = _SpillTable_61.get_or_init(|| unsafe { __static_init__SpillTable_61() });
    &mut (*(cell as *const _SpillTable_61_SyncCell<[i8; 16]> as *mut _SpillTable_61_SyncCell<[i8; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _gigundo_62_SyncCell<T>(T);
impl<T> std::ops::Deref for _gigundo_62_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _gigundo_62_SyncCell<T> {}
unsafe impl<T> Send for _gigundo_62_SyncCell<T> {}

pub unsafe fn __static_init__gigundo_62() -> _gigundo_62_SyncCell<[i16; 26]> {
    _gigundo_62_SyncCell(unsafe {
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

    })
}

/// The static, initialised exactly once.
pub static _gigundo_62: std::sync::OnceLock<_gigundo_62_SyncCell<[i16; 26]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _gigundo_62_get() -> &'static [i16; 26] {
    &_gigundo_62.get_or_init(|| unsafe { __static_init__gigundo_62() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _gigundo_62_get_mut() -> &'static mut [i16; 26] {
    let cell = _gigundo_62.get_or_init(|| unsafe { __static_init__gigundo_62() });
    &mut (*(cell as *const _gigundo_62_SyncCell<[i16; 26]> as *mut _gigundo_62_SyncCell<[i16; 26]>)).0
}
pub unsafe fn Distance_67(mut target1: u16, mut target2: u16) -> i32 {
    return (unsafe {
        let _coord1: u32 = (unsafe { As_Coord_68(target1) });
        let _coord2: u32 = (unsafe { As_Coord_68(target2) });
        Distance_42(_coord1, _coord2)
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
    pub Type: AnimType,
    pub Size: i32,
    pub Biggest: i32,
    pub Damage: u32,
    pub Delay: u8,
    pub Start: i32,
    pub LoopStart: i32,
    pub LoopEnd: i32,
    pub Stages: i32,
    pub Loops: c_char,
    pub Sound: VocType,
    pub ChainTo: AnimType,
    pub VirtualStages: i32,
    pub VirtualScale: i32,
    pub VirtualAnim: AnimType,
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
pub unsafe fn Remap_Table(
        this: *const Self,
        mut forced: bool,
        mut shade: bool,
    ) -> *const c_void {
        return ((*this).RemapTableValue);
    }
pub unsafe fn As_Pointer(mut house: HousesType) -> *mut HouseClass {
        if ((house as i32) < (0)) || ((house as i32) >= (10)) {
            return std::ptr::null_mut();
        }
        return (&mut (*CNC_Houses_144_get_mut())
            [(house as i32) as usize] as *mut HouseClass);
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
pub struct CellClass {
    pub BuildingHere: bool,
    pub TerrainVal: *const c_void,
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
    pub unsafe fn Cell_Terrain(this: *const Self) -> *const c_void {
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
    pub UnitShadow: *const c_void,
    pub WhiteTranslucentTable: *const c_void,
    pub TranslucentTable: *const c_void,
    pub RemapTables: [[*const c_void; 4]; 10],
}
impl MapClass {
    pub unsafe fn operator_index_2(this: *mut Self, mut coord: u32) -> *mut CellClass {
        return &mut ((*StubMapCells_69_get_mut())
            [((((unsafe { Coord_Cell_41(coord) }) as u16) as i32) & (16383)) as usize]);
    }
    pub unsafe fn operator_index_3(this: *const Self, mut coord: u32) -> *const CellClass {
        return &((*StubMapCells_69_get_mut())
            [((((unsafe { Coord_Cell_41(coord) }) as u16) as i32) & (16383)) as usize]);
    }
    pub unsafe fn operator_index_4(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return &mut ((*StubMapCells_69_get_mut())
            [(((cell as u16) as i32) & (16383)) as usize]);
    }
    pub unsafe fn operator_index_5(this: *const Self, mut cell: i16) -> *const CellClass {
        return &((*StubMapCells_69_get_mut())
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
        mut x: *mut i32,
        mut y: *mut i32,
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
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub SaveLoadPadding: [u8; 8],
}
impl AbstractClass {
pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        (&raw mut (*this).RTTI).write(rtti);
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).Coord).write(4294967295_u32);
                (&raw mut (*this).IsRecentlyCreated).write(0_u32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
        {
            let mut __tmp_2 = { ((*this).SaveLoadPadding.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_2 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 8]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_2
        };
    }
pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).ID).write(0);
        (&raw mut (*this).Coord).write(0_u32);
                (&raw mut (*this).IsRecentlyCreated).write(0_u32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
        {
            let mut __tmp_3 = { ((*this).SaveLoadPadding.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_3 as *mut u8;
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
pub unsafe fn Delete_This(this: *mut Self) {
        AnimClass::destroy(this as *mut AnimClass);
        AnimClass::operator_delete(this as *mut c_void);
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct ObjectClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub Coord: u32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub SaveLoadPadding: [u8; 8],
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask: u16,
    pub IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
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
        AbstractClass::construct_2(this as *mut AbstractClass, rtti, id);
        ObjectTypeClass::construct_1(&raw mut (*this).StubTypeObj, std::ptr::null());
        (&raw mut (*this).IsDown).write(0_u32);
        (&raw mut (*this).IsToDamage).write(0_u32);
        (&raw mut (*this).IsToDisplay).write(0_u32);
        (&raw mut (*this).IsInLimbo).write(1_u32);
        (&raw mut (*this).IsSelected).write(0_u32);
        (&raw mut (*this).IsSelectedMask).write(0_u16);
        (&raw mut (*this).IsAnimAttached).write(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Strength).write(255_i16);
        (&raw mut (*this).SaveLoadPadding_ObjectClass).write([0_u8; 16]);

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
            let mut __tmp_5 = { ((*this).SaveLoadPadding_ObjectClass.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_5 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 16]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_5
        };
    }
pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        AbstractClass::construct_1(this as *mut AbstractClass, x);
        (&raw mut (*this).IsDown).write(0_u32);
        (&raw mut (*this).IsToDamage).write(0_u32);
        (&raw mut (*this).IsToDisplay).write(0_u32);
        (&raw mut (*this).IsInLimbo).write(0_u32);
        (&raw mut (*this).IsSelected).write(0_u32);
        (&raw mut (*this).IsSelectedMask).write(0_u16);
        (&raw mut (*this).IsAnimAttached).write(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Strength).write(0_i16);
        (&raw mut (*this).SaveLoadPadding_ObjectClass).write([0_u8; 16]);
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
            let mut __tmp_6 = { ((*this).SaveLoadPadding_ObjectClass.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_6 as *mut u8;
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
        return (unsafe { ObjectClass::Center_Coord(this as *mut ObjectClass) });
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
        if (*GameActive_64_get_mut())
            && (!((*this).IsInLimbo != 0))
        {
            (unsafe { ObjectClass::Unselect_All_Players(this as *mut ObjectClass) });
            (unsafe { ObjectClass::Detach_All(this as *mut ObjectClass, true) });
            (unsafe { ObjectClass::Mark(this as *mut ObjectClass, MarkType_MARK_UP) });
            (unsafe {
                let _object: *const ObjectClass = (this).cast_const();
                let _layer: LayerType =
                    (unsafe { ObjectClass::In_Which_Layer((this).cast_const()) });
                MapClass::Remove(
                    &raw mut (*Map_70_get_mut()),
                    _object,
                    _layer,
                )
            });
            if ((*(unsafe { ObjectClass::Class_Of((this).cast_const()) })).IsSentient != 0) {
                (unsafe {
                    LogicStub::Delete(
                        &raw mut (*Logic_71_get_mut()),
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
pub unsafe fn Unlimbo(this: *mut Self, mut coord: u32) -> bool {
        (*this).UnlimboCalls.postfix_inc();
        if ((*GameActive_64_get_mut())
            && ((*this).IsInLimbo != 0))
            && (!((*this).IsDown != 0))
        {
            if ((*ScenarioInit_65_get_mut()) != 0)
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
                if (unsafe { ObjectClass::Mark(this as *mut ObjectClass, MarkType_MARK_DOWN) }) {
                    if ((*this).IsActive != 0) {
                        if (((unsafe { ObjectClass::In_Which_Layer((this).cast_const()) }) as i32)
                            != (LayerType_LAYER_NONE as i32))
                        {
                            (unsafe {
                                let _object: *const ObjectClass = (this).cast_const();
                                let _layer: LayerType =
                                    (unsafe { ObjectClass::In_Which_Layer((this).cast_const()) });
                                MapClass::Submit(
                                    &raw mut (*Map_70_get_mut()),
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
                                    &raw mut (*Logic_71_get_mut()),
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
                    &raw mut (*Map_70_get_mut()),
                    coord,
                    &mut x,
                    &mut y,
                )
            }) {
                if (((*this).RTTI as i32) == (RTTIType_RTTI_ANIM as i32)) {
                    (unsafe { (*(this as *mut AnimClass)).Draw_It(x, y, WindowNumberType_WINDOW_TACTICAL) });
                } else {
                    (unsafe { ObjectClass::Draw_It(this as *mut ObjectClass, x, y, WindowNumberType_WINDOW_TACTICAL) });
                }
                return (true);
            }
        }
        return (false);
    }
pub unsafe fn Owner(this: *const Self) -> HousesType {
        if (unsafe { ObjectClass::Is_Techno(this as *mut ObjectClass) }) {
            let mut tech: *const TechnoClass = (this as *const TechnoClass);
            return (unsafe { TechnoClass::Owner(&raw const (*tech)) });
        }
        return (HousesType_HOUSE_NONE);
    }
pub unsafe fn Mark(this: *mut Self, mut mark: MarkType) -> bool {
        (*this).MarkCalls.postfix_inc();
        if (!((*this).IsInLimbo != 0)) && ((*this).IsActive != 0) {
            if ((mark as i32) == (MarkType_MARK_CHANGE as i32)) {
                if ((*this).IsToDisplay != 0) {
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
                            let _cell: i16 = (unsafe { Coord_Cell_41((*this).Coord) });
                            let _object: *mut ObjectClass = this;
                            MapClass::Overlap_Up(
                                &raw mut (*Map_70_get_mut()),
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
                            let _cell: i16 = (unsafe { Coord_Cell_41((*this).Coord) });
                            let _object: *mut ObjectClass = this;
                            MapClass::Overlap_Down(
                                &raw mut (*Map_70_get_mut()),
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
                cell = (unsafe { Coord_Cell_41((*this).Coord) });
            } else {
                tech = std::ptr::null_mut();
            }
            if ((mark as i32) == (MarkType_MARK_DOWN as i32)) && (!((*this).IsDown != 0)) {
                if ((!(tech).is_null())
                    && (((*Session_1_get_mut()).Type as i32)
                        == (GameEnum_GAME_NORMAL as i32)))
                    && (((unsafe { ObjectClass::In_Which_Layer((this).cast_const()) }) as i32)
                        == (LayerType_LAYER_GROUND as i32))
                {
                    (unsafe {
                        CellClass::Adjust_Threat(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_4(
                                    &raw mut (*Map_70_get_mut()),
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
                    && (((*Session_1_get_mut()).Type as i32)
                        == (GameEnum_GAME_NORMAL as i32)))
                    && (((unsafe { ObjectClass::In_Which_Layer((this).cast_const()) }) as i32)
                        == (LayerType_LAYER_GROUND as i32))
                {
                    (unsafe {
                        CellClass::Adjust_Threat(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_4(
                                    &raw mut (*Map_70_get_mut()),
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
                            &raw mut (*Map_70_get_mut()),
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
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub SaveLoadPadding: [u8; 8],
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask: u16,
    pub IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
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
    pub House: *mut HouseClass,
    pub RiskValue: i32,
}
impl TechnoClass {
    pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        ObjectClass::construct_2(this as *mut ObjectClass, rtti, id);
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).RiskValue).write(0);
    }
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        ObjectClass::construct_1(this as *mut ObjectClass, x);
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

pub type StructType = c_char;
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
#[derive(Clone)]
pub struct BuildingClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub Coord: u32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub SaveLoadPadding: [u8; 8],
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask: u16,
    pub IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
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
    pub House: *mut HouseClass,
    pub RiskValue: i32,
    pub Type: StructType,
}
impl BuildingClass {
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        TechnoClass::construct_1(this as *mut TechnoClass, x);
        (&raw mut (*this).Type).write(StructType_STRUCT_NONE);
    }
    pub unsafe fn operator_eq(this: *const Self, mut t: StructType) -> bool {
        return (((*this).Type as i32) == (t as i32));
    }
    pub unsafe fn operator_ne(this: *const Self, mut t: StructType) -> bool {
        return (((*this).Type as i32) != (t as i32));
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
pub type UnitType = c_char;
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
#[derive(Clone)]
pub struct UnitClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub Coord: u32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub SaveLoadPadding: [u8; 8],
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask: u16,
    pub IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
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
    pub House: *mut HouseClass,
    pub RiskValue: i32,
    pub Type: UnitType,
}
impl UnitClass {
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        TechnoClass::construct_1(this as *mut TechnoClass, x);
        (&raw mut (*this).Type).write(UnitType_UNIT_NONE);
    }
    pub unsafe fn operator_eq(this: *const Self, mut t: UnitType) -> bool {
        return (((*this).Type as i32) == (t as i32));
    }
    pub unsafe fn operator_ne(this: *const Self, mut t: UnitType) -> bool {
        return (((*this).Type as i32) != (t as i32));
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
#[derive(Copy, Clone)]
pub struct StageClass {
    pub Stage: u16,
    pub StageTimer: u8,
    pub Rate: u8,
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
        (*CtorCalls_95_get_mut()).postfix_inc();
        (*LastType_96_get_mut()) = type_;
        (*LastCoord_97_get_mut()) = coord;
    }
pub unsafe fn operator_new(mut _a0: usize) -> *mut c_void {
        (*AllocateCalls_93_get_mut()).postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*SMUDGE_POOL_SLOTS_155_get_mut()))
            {
                'for_body: {
                    if !((*SmudgeSlotUsed_157_get_mut())
                        [(i) as usize])
                    {
                        (*SmudgeSlotUsed_157_get_mut())
                            [(i) as usize] = true;
                        return ((*SmudgeStorage_156_get_mut())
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
        (*FreeCalls_94_get_mut()).postfix_inc();
        if (ptr).is_null() {
            return;
        }
        let mut raw_: *const u8 = (ptr as *const u8);
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*SMUDGE_POOL_SLOTS_155_get_mut()))
            {
                'for_body: {
                    if ((raw_)
                        == (((*SmudgeStorage_156_get_mut())
                            [(i) as usize]
                            .as_mut_ptr() as *const u8)))
                    {
                        (*SmudgeSlotUsed_157_get_mut())
                            [(i) as usize] = false;
                    }
                }
                i.postfix_inc();
            }
        }
    }
pub unsafe fn Reset() {
        (*AllocateCalls_93_get_mut()) = 0;
        (*FreeCalls_94_get_mut()) = 0;
        (*CtorCalls_95_get_mut()) = 0;
        (*LastType_96_get_mut()) = SmudgeType_SMUDGE_NONE;
        (*LastCoord_97_get_mut()) = 0_u32;
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*SMUDGE_POOL_SLOTS_155_get_mut()))
            {
                'for_body: {
                    (*SmudgeSlotUsed_157_get_mut())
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
                < (*SMUDGE_POOL_SLOTS_155_get_mut()))
            {
                'for_body: {
                    if (*SmudgeSlotUsed_157_get_mut())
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
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct FILETIME {
    pub dwLowDateTime: u32,
    pub dwHighDateTime: u32,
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
                delay = (*_adjust_99_get_mut())
                    [((delay) - (1)) as usize]
                    [(*GameSpeed_98_get_mut()) as usize];
            } else {
                delay = (((delay) * (8))
                    / ((*GameSpeed_98_get_mut()) + (1)));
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
struct _adjust_99_SyncCell<T>(T);
impl<T> std::ops::Deref for _adjust_99_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _adjust_99_SyncCell<T> {}
unsafe impl<T> Send for _adjust_99_SyncCell<T> {}

pub unsafe fn __static_init__adjust_99() -> _adjust_99_SyncCell<[[i32; 8]; 4]> {
    _adjust_99_SyncCell(unsafe {
    [
        [2, 2, 1, 1, 1, 1, 1, 1],
        [3, 3, 3, 2, 2, 2, 1, 1],
        [5, 4, 4, 3, 3, 2, 2, 1],
        [7, 6, 5, 4, 4, 4, 3, 2],
    ]

    })
}

/// The static, initialised exactly once.
pub static _adjust_99: std::sync::OnceLock<_adjust_99_SyncCell<[[i32; 8]; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _adjust_99_get() -> &'static [[i32; 8]; 4] {
    &_adjust_99.get_or_init(|| unsafe { __static_init__adjust_99() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _adjust_99_get_mut() -> &'static mut [[i32; 8]; 4] {
    let cell = _adjust_99.get_or_init(|| unsafe { __static_init__adjust_99() });
    &mut (*(cell as *const _adjust_99_SyncCell<[[i32; 8]; 4]> as *mut _adjust_99_SyncCell<[[i32; 8]; 4]>)).0
}
#[repr(C)]
#[derive(Clone)]
pub struct AnimClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub Coord: u32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub SaveLoadPadding: [u8; 8],
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask: u16,
    pub IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Strength: i16,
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

    pub Object: *mut ObjectClass,
    pub SortTarget: u16,
    pub OwnerHouse: HousesType,
    pub Loops: c_char,
    pub AnimFlags: u32,
    pub VisibleFlags: u32,
    pub Stage: StageClass,
    pub Class: *const AnimTypeClass,
    pub Delay: u8,
    pub Accum: u8,
    pub VirtualAnim: *mut AnimClass,
    pub KillTime: u64,
    pub SaveLoadPadding_AnimClass: [u8; 24],
}
impl AnimClass {
pub unsafe fn construct_1(
        this: *mut Self,
        mut animnum: AnimType,
        mut coord: u32,
        mut timedelay: u8,
        mut loop_: c_char,
        mut alt: bool,
    ) {
        ObjectClass::construct_0(this as *mut ObjectClass);
        StageClass::construct_0(&raw mut (*this).Stage);
        (&raw mut (*this).Object).write(std::ptr::null_mut());
        (&raw mut (*this).SortTarget).write(0_u16);
        (&raw mut (*this).OwnerHouse).write((0 as c_char));
        (&raw mut (*this).Loops).write((0 as c_char));
        (&raw mut (*this).AnimFlags).write(0_u32);
        (&raw mut (*this).VisibleFlags).write(0_u32);
        (&raw mut (*this).Class)
            .write((unsafe { AnimTypeClass::As_Reference(animnum) }).cast_const());
        (&raw mut (*this).Delay).write(0_u8);
        (&raw mut (*this).Accum).write(0_u8);
        (&raw mut (*this).VirtualAnim).write(std::ptr::null_mut());
        (&raw mut (*this).KillTime).write(0_u64);
        (&raw mut (*this).SaveLoadPadding_AnimClass).write([0_u8; 24]);
        (*this).Object = std::ptr::null_mut();
        (*this).SortTarget = (0_u16);
        (*this).OwnerHouse = HousesType_HOUSE_NONE;
        (*this).KillTime = 0_u64;
        if (((*(*this).Class).Stages) == (-1_i32)) {
            (*(&raw const (*(*this).Class).Stages).cast_mut()) = (unsafe {
                Get_Build_Frame_Count_102(
                    (unsafe { ObjectTypeClass::Get_Image_Data(&raw const (*((*this).Class as *const ObjectTypeClass))) }),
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
                        &raw const (*Options_100_get_mut()),
                        ((*(*this).Class).Delay as i32),
                    )
                }) as u8);
                StageClass::Set_Rate(&raw mut (*this).Stage, _rate)
            });
        } else {
            (unsafe {
                let _rate: u8 = (*(*this).Class).Delay;
                StageClass::Set_Rate(&raw mut (*this).Stage, _rate)
            });
        }
        (unsafe { StageClass::Set_Stage(&raw mut (*this).Stage, 0) });
        (*this).Accum = 0_u8;
        coord = (unsafe { AnimClass::Adjust_Coord(this, coord) });
        (unsafe { ObjectClass::Unlimbo(this as *mut ObjectClass, coord) });
        (*this).VisibleFlags = (-1_i32 as u32);
        if (((unsafe { AnimClass::to_AnimType(&raw const (*this)) }) as i32)
            == (AnimType_ANIM_LZ_SMOKE as i32))
        {
            (unsafe {
                MapClass::Sight_From(
                    &raw mut (*Map_70_get_mut()),
                    (*PlayerPtr_66_get_mut()),
                    (unsafe { Coord_Cell_41(coord) }),
                    4,
                    false,
                )
            });
        }
        (*this).Delay = timedelay;
        if (((*(*this).Class).Loops as i32) >= (0)) {
            (*this).Loops = ((((if (((loop_) as i32) > ((1 as c_char) as i32)) {
                (loop_)
            } else {
                (1 as c_char)
            }) as i32)
                * ((*(*this).Class).Loops as i32)) as c_char);
            (*this).Loops = (if ((((*this).Loops) as i32) > ((1 as c_char) as i32)) {
                ((*this).Loops)
            } else {
                (1 as c_char)
            });
        } else {
            (*this).Loops = (*(*this).Class).Loops;
        }
        ((*this)).AnimFlags = (((*this)).AnimFlags & !1_u32) | (((((false as u32)) as u32) & 1) << 0);
        ((*this)).AnimFlags = (((*this)).AnimFlags & !2_u32) | (((((true as u32)) as u32) & 1) << 1);
        ((*this)).AnimFlags = (((*this)).AnimFlags & !4_u32) | (((((alt as u32)) as u32) & 1) << 2);
        ((*this)).AnimFlags = (((*this)).AnimFlags & !8_u32) | (((((false as u32)) as u32) & 1) << 3);
        if !((*this).Delay != 0) {
            (unsafe { AnimClass::Start(this) });
        }
        if (((*(*this).Class).VirtualAnim as i32) != (AnimType_ANIM_NONE as i32)) {
            (*this).VirtualAnim = {
                let mut __p: *mut AnimClass = (AnimClass::operator_new(std::mem::size_of::<AnimClass>()) as *mut AnimClass);
                if !__p.is_null() { AnimClass::construct_1(
                    __p,
                    (*(*this).Class).VirtualAnim,
                    (*this).Coord,
                    timedelay,
                    loop_,
                    alt,
                ); }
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
        ((*this)).AnimFlags = (((*this)).AnimFlags & !8_u32) | (((((true as u32)) as u32) & 1) << 3);
    }
pub unsafe fn Make_Visible(this: *mut Self) {
        ((*this)).AnimFlags = (((*this)).AnimFlags & !8_u32) | (((((false as u32)) as u32) & 1) << 3);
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
pub unsafe fn Sort_Y(&self) -> u32 {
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
pub unsafe fn Center_Coord(&self) -> u32 {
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
pub unsafe fn Render(&mut self, forced: bool) -> bool {
        if (self.Delay != 0) {
            return (false);
        }
        self.IsToDisplay = (true as u32);
        return (unsafe { ObjectClass::Render((self as *mut AnimClass) as *mut ObjectClass, forced) });
    }
pub unsafe fn Draw_It(&mut self, mut x: i32, mut y: i32, window: WindowNumberType) {
        let render_legacy: bool = (!(((self.AnimFlags >> 3) & 1) != 0))
            && ((((*self.Class).VirtualAnim as i32) == (AnimType_ANIM_NONE as i32))
                || ((window as i32) != (WindowNumberType_WINDOW_VIRTUAL as i32)));
        let render_virtual: bool = (!((self.VirtualAnim).is_null()))
            && ((window as i32) == (WindowNumberType_WINDOW_VIRTUAL as i32));
        if render_legacy {
            let shapefile: *const c_void =
                (unsafe { ObjectTypeClass::Get_Image_Data(&raw const (*(self.Class as *const ObjectTypeClass))) });
            if !(shapefile).is_null() {
                let mut transtable: *const c_void = std::ptr::null();
                let shapenum: i32 = (((*self.Class).Start)
                    + (unsafe { StageClass::Fetch_Stage(&raw mut self.Stage) }));
                let mut remap: *const c_void = std::ptr::null();
                let mut flags: i32 = ((32) | (16));
                let mut width: i32 = 0;
                let mut height: i32 = 0;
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
                                (*Map_70_get_mut()).UnitShadow;
                            break 'switch;
                        }
                        __v if __v == (AnimType_ANIM_FLAG as i32) => {
                            x += (((24) / (2)) - (2));
                            y += ((((3) * (24)) / (4))
                                - (unsafe { Get_Build_Frame_Height_117(shapefile) }));
                            transtable =
                                (*Map_70_get_mut()).UnitShadow;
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
                    transtable = (*Map_70_get_mut())
                        .WhiteTranslucentTable;
                }
                if (!(!(transtable).is_null())) && ((*self.Class).IsTranslucent != 0) {
                    transtable =
                        (*Map_70_get_mut()).TranslucentTable;
                }
                if (((self.AnimFlags >> 2) & 1) != 0) {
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
                        remap = (*Map_70_get_mut())
                            .RemapTables[(HousesType_HOUSE_GOOD) as usize]
                            [(0) as usize];
                    }
                }
                if !(transtable).is_null() {
                    flags = ((flags) | (4096));
                }
                if ((window as i32) == (WindowNumberType_WINDOW_VIRTUAL as i32))
                    || ((unsafe { StageClass::Fetch_Stage(&raw mut self.Stage) })
                        < ((*self.Class).Stages))
                {
                    (unsafe {
                        let _object: *const ObjectClass = (self as *mut AnimClass) as *const ObjectClass;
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
pub unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        if (unsafe { ObjectClass::Mark((self as *mut AnimClass) as *mut ObjectClass, mark) }) {
            (unsafe {
                let _cell: i16 = (unsafe { Coord_Cell_41((unsafe { self.Center_Coord() })) });
                let _list: *const i16 = (unsafe { self.Overlap_List() });
                MapClass::Refresh_Cells(
                    &raw mut (*Map_70_get_mut()),
                    _cell,
                    _list,
                )
            });
            return (true);
        }
        return (false);
    }
pub unsafe fn Overlap_List(&self) -> *const i16 {
        'switch: {
            match { ((*self.Class).Type as i32) } {
                __v if __v == (AnimType_ANIM_CHEM_N as i32)
                    || __v == (AnimType_ANIM_FLAME_N as i32) =>
                {
                    return (*OverlapN_106_get_mut()).as_ptr();
                }
                __v if __v == (AnimType_ANIM_CHEM_NW as i32)
                    || __v == (AnimType_ANIM_FLAME_NW as i32) =>
                {
                    return (*OverlapNW_107_get_mut())
                        .as_ptr();
                }
                __v if __v == (AnimType_ANIM_CHEM_W as i32)
                    || __v == (AnimType_ANIM_FLAME_W as i32) =>
                {
                    return (*OverlapW_108_get_mut()).as_ptr();
                }
                __v if __v == (AnimType_ANIM_CHEM_SW as i32)
                    || __v == (AnimType_ANIM_FLAME_SW as i32) =>
                {
                    return (*OverlapSW_109_get_mut())
                        .as_ptr();
                }
                __v if __v == (AnimType_ANIM_CHEM_S as i32)
                    || __v == (AnimType_ANIM_FLAME_S as i32) =>
                {
                    return (*OverlapS_110_get_mut()).as_ptr();
                }
                __v if __v == (AnimType_ANIM_CHEM_SE as i32)
                    || __v == (AnimType_ANIM_FLAME_SE as i32) =>
                {
                    return (*OverlapSE_111_get_mut())
                        .as_ptr();
                }
                __v if __v == (AnimType_ANIM_CHEM_E as i32)
                    || __v == (AnimType_ANIM_FLAME_E as i32) =>
                {
                    return (*OverlapE_112_get_mut()).as_ptr();
                }
                __v if __v == (AnimType_ANIM_CHEM_NE as i32)
                    || __v == (AnimType_ANIM_FLAME_NE as i32) =>
                {
                    return (*OverlapNE_113_get_mut())
                        .as_ptr();
                }
                __v if __v == (AnimType_ANIM_ION_CANNON as i32) => {
                    return (*OverlapIon_114_get_mut())
                        .as_ptr();
                }
                __v if __v == (AnimType_ANIM_ATOM_BLAST as i32) => {
                    return (*OverlapAtom_115_get_mut())
                        .as_ptr();
                }
                __v if __v == (AnimType_ANIM_FLAG as i32) => {
                    return (*OverlapFlag_116_get_mut())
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
    pub unsafe fn destroy(this: *mut Self) {
        if (*GameActive_64_get_mut()) {
            if (!((*this).Object).is_null()) {
                let to: *mut ObjectClass = (*this).Object;
                (unsafe {
                    MapClass::Remove(
                        &raw mut (*Map_70_get_mut()),
                        this as *const ObjectClass,
                        (unsafe { (*(this).cast_const()).In_Which_Layer() }),
                    )
                });
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe { AnimPoolClass::Count(&raw const (*Anims_92_get_mut())) }))
                {
                    'for_body: {
                        let other: *mut AnimClass = (unsafe {
                            AnimPoolClass::Ptr(&raw const (*Anims_92_get_mut()), index)
                        });
                        if ((other) != (this)) && (((*other).Object) == (to)) {
                            break 'loop_;
                        }
                    }
                    index.postfix_inc();
                }
                if ((index)
                    == (unsafe { AnimPoolClass::Count(&raw const (*Anims_92_get_mut())) }))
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
                    Coord_Add_31(
                        ObjectClass::Center_Coord(&raw const (*to)),
                        (*this).Coord,
                    )
                });
                (*this).Object = std::ptr::null_mut();
            }
            (unsafe { ObjectClass::Limbo(this as *mut ObjectClass) });
        }
    }
pub unsafe fn Occupy_List(&self) -> *const i16 {
        return ((*_simple_105_get_mut()).as_mut_ptr())
            .cast_const();
    }
pub unsafe fn Init() {
        let mut ptr: *mut AnimClass = std::ptr::null_mut();
        (unsafe {
            AnimPoolClass::Free_All(
                &raw mut (*Anims_92_get_mut()),
            )
        });
        ptr = {
            let mut __p: *mut AnimClass = (AnimClass::operator_new(std::mem::size_of::<AnimClass>()) as *mut AnimClass);
            if !__p.is_null() { AnimClass::construct_0(__p); }
            __p
        };
        (*VTable_101_get_mut()) = unsafe {
            ((ptr as *mut u8).add(::std::mem::size_of::<AbstractClass>() - 4) as *const *mut c_void).read_unaligned()
        };
        AnimClass::destroy(ptr);
        AnimClass::operator_delete(ptr as *mut c_void);
    }
pub unsafe fn operator_new(mut _a0: usize) -> *mut c_void {
        let mut ptr: *mut c_void = (unsafe {
            AnimPoolClass::Allocate(
                &raw mut (*Anims_92_get_mut()),
            )
        });
        if !(ptr).is_null() {
            (unsafe { AbstractClass::Set_Active(&raw mut (*(ptr as *mut AbstractClass))) });
        }
        return (ptr);
    }
pub unsafe fn operator_delete(mut ptr: *mut c_void) {
        if !(ptr).is_null() {
            (*(ptr as *mut AnimClass)).IsActive = (false as u32);
        }
        (unsafe {
            AnimPoolClass::Free(
                &raw mut (*Anims_92_get_mut()),
                (ptr as *mut AnimClass),
            )
        });
    }
pub unsafe fn AI(&mut self) {
        if (!(self.Delay != 0)) && ((*self.Class).IsGroundLayer != 0) {
            (unsafe {
                let _cell: i16 = (unsafe { Coord_Cell_41((unsafe { self.Center_Coord() })) });
                let _list: *const i16 = (unsafe { self.Overlap_List() });
                MapClass::Refresh_Cells(
                    &raw mut (*Map_70_get_mut()),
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
                            &raw mut (*Map_70_get_mut()),
                            (unsafe { Coord_Cell_41((unsafe { self.Center_Coord() })) }),
                        )
                    })),
                )
            })
        {
            (self).AnimFlags = ((self).AnimFlags & !1_u32) | (((((true as u32)) as u32) & 1) << 0);
        }
        if ((self.KillTime) > (0_u64)) {
            let mut ft: FILETIME = <FILETIME>::default();
            (unsafe { GetSystemTimeAsFileTime_119((&mut ft as *mut FILETIME)) });
            let now: u64 =
                (ft.dwLowDateTime as u64).wrapping_add(((ft.dwHighDateTime as u64) << (32_u64)));
            if ((now) >= (self.KillTime)) {
                (self).AnimFlags = ((self).AnimFlags & !1_u32) | (((((true as u32)) as u32) & 1) << 0);
            }
        }
        if (((self.AnimFlags >> 0) & 1) != 0) {
            (unsafe { AbstractClass::Delete_This(((self as *mut AnimClass) as *mut AbstractClass)) });
            return;
        }
        if (((self.AnimFlags >> 1) & 1) != 0) {
            (self).AnimFlags = ((self).AnimFlags & !2_u32) | (((((false as u32)) as u32) & 1) << 1);
            return;
        }
        if (((*self.Class).Stages) == (-1_i32)) {
            (*(&raw const (*self.Class).Stages).cast_mut()) = (unsafe {
                Get_Build_Frame_Count_102(
                    (unsafe { ObjectTypeClass::Get_Image_Data(&raw const (*(self.Class as *const ObjectTypeClass))) }),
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
            if (unsafe { StageClass::Graphic_Logic(&raw mut self.Stage) }) {
                let stage: i32 = (unsafe { StageClass::Fetch_Stage(&raw mut self.Stage) });
                if ((!(self.Object).is_null()) && ((*self.Class).Damage != 0))
                    && ((stage) < ((*self.Class).Stages))
                {
                    let mut accum: u32 = (self.Accum as u32);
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
                                    AbstractClass::Delete_This(self.VirtualAnim as *mut AbstractClass)
                                });
                            }
                            (unsafe { AbstractClass::Delete_This(((self as *mut AnimClass) as *mut AbstractClass)) });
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
                            StageClass::Set_Stage(&raw mut self.Stage, _stage)
                        });
                    } else {
                        if (((*self.Class).VirtualAnim as i32) != (AnimType_ANIM_NONE as i32)) {
                            (unsafe { AnimClass::Make_Invisible((self as *mut AnimClass)) });
                            if (self.VirtualAnim).is_null() {
                                if (((*self.Class).ChainTo as i32) != (AnimType_ANIM_NONE as i32)) {
                                    (unsafe { AnimClass::Chain((self as *mut AnimClass)) });
                                } else {
                                    (unsafe {
                                        AbstractClass::Delete_This(((self as *mut AnimClass) as *mut AbstractClass))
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
                                        AbstractClass::Delete_This(((self as *mut AnimClass) as *mut AbstractClass))
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
    }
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
            let _object: *const ObjectClass = this as *const ObjectClass;
            let _layer: LayerType = (unsafe { (*(this).cast_const()).In_Which_Layer() });
            MapClass::Remove(
                &raw mut (*Map_70_get_mut()),
                _object,
                _layer,
            )
        });
        (*this).Object = obj;
        (unsafe {
            let _object: *const ObjectClass = this as *const ObjectClass;
            let _layer: LayerType = (unsafe { (*(this).cast_const()).In_Which_Layer() });
            MapClass::Submit(
                &raw mut (*Map_70_get_mut()),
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
pub unsafe fn Sort_Above(this: *mut Self, mut target: u16) {
        (*this).SortTarget = target;
    }
pub unsafe fn In_Which_Layer(&self) -> LayerType {
        if (!(self.Object).is_null()) || ((*self.Class).IsGroundLayer != 0) {
            return (LayerType_LAYER_GROUND);
        }
        return (LayerType_LAYER_AIR);
    }
pub unsafe fn Start(this: *mut Self) {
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
                    &raw const (*Map_70_get_mut()),
                    cell,
                )
            })
        {
            let mut unit: *mut UnitClass = (unsafe {
                CellClass::Cell_Unit(
                    &raw const (*(unsafe {
                        MapClass::operator_index_4(
                            &raw mut (*Map_70_get_mut()),
                            cell,
                        )
                    })),
                )
            });
            if (!(unit).is_null())
                && (unsafe { UnitClass::operator_eq(&raw const (*unit), UnitType_UNIT_GUNBOAT) })
            {
                (unsafe { AnimClass::Attach_To(this, unit as *mut ObjectClass) });
            }
        }
    }
pub unsafe fn Middle(this: *mut Self) {
        let mut cell: i16 =
            (unsafe { Coord_Cell_41((unsafe { (*(this).cast_const()).Center_Coord() })) });
        let mut cellptr: *mut CellClass = (&mut (*(unsafe {
            MapClass::operator_index_4(
                &raw mut (*Map_70_get_mut()),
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
                                &raw const (*Logic_71_get_mut()),
                            )
                        }))
                    {
                        'for_body: {
                            let mut obj: *mut ObjectClass = (unsafe {
                                LogicStub::operator_index(
                                    &raw const (*Logic_71_get_mut()),
                                    index,
                                )
                            });
                            if ((!(obj).is_null())
                                && (unsafe {
                                    (CNC_IsTechno_RTTI((*obj).RTTI))
                                }))
                                && (((unsafe {
                                    TechnoClass::Owner(&raw const (*(obj as *const TechnoClass)))
                                }) as i32)
                                    == ((*this).OwnerHouse as i32))
                            {
                                backup = (obj as *mut TechnoClass);
                                if (((unsafe { AbstractClass::What_Am_I(&raw const (*(obj as *const AbstractClass))) })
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
            if ((*GameToPlay_0_get_mut())
                == (GameEnum_GAME_NORMAL as i32))
            {
                radius = 4;
                rawdamage = 1000;
                (unsafe {
                    Fade_Palette_To_122(
                        (*WhitePalette_72_get_mut()),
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
                            'loop__3: while ((y) <= (radius)) {
                                'for_body_3: {
                                    let mut xpos: i32 = ((unsafe { Cell_X_20(cell) }) + (x));
                                    let mut ypos: i32 = ((unsafe { Cell_Y_21(cell) }) + (y));
                                    if ((xpos as u32) > (64_u32)) {
                                        break 'for_body_3;
                                    }
                                    if ((ypos as u32) > (64_u32)) {
                                        break 'for_body_3;
                                    }
                                    let mut tcell: i16 = (unsafe { XY_Cell_26(xpos, ypos) });
                                    if !(unsafe {
                                        MapClass::In_Radar(
                                            &raw const (*Map_70_get_mut()),
                                            tcell,
                                        )
                                    }) {
                                        break 'for_body_3;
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
                                            (building as *mut TechnoClass),
                                            WarheadType_WARHEAD_FIRE,
                                        )
                                    });
                                    {
                                        let mut __p: *mut SmudgeClass =
                                            (SmudgeClass::operator_new(std::mem::size_of::<SmudgeClass>()) as *mut SmudgeClass);
                                        if !__p.is_null() { SmudgeClass::construct_2(
                                            __p,
                                            (unsafe {
                                                Random_Pick_45(
                                                    SmudgeType_SMUDGE_SCORCH1,
                                                    SmudgeType_SMUDGE_SCORCH6,
                                                )
                                            }),
                                            (unsafe { Cell_Coord_27(tcell) }),
                                        ); }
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
            if ((*GameToPlay_0_get_mut())
                == (GameEnum_GAME_NORMAL as i32))
            {
                (unsafe {
                    Fade_Palette_To_122(
                        (*GamePalette_73_get_mut()),
                        15,
                        std::ptr::null(),
                    )
                });
            }
        }
        if ((*(*this).Class).IsScorcher != 0) {
            {
                let mut __p: *mut SmudgeClass = (SmudgeClass::operator_new(std::mem::size_of::<SmudgeClass>()) as *mut SmudgeClass);
                if !__p.is_null() { SmudgeClass::construct_2(
                    __p,
                    (unsafe {
                        Random_Pick_45(SmudgeType_SMUDGE_SCORCH1, SmudgeType_SMUDGE_SCORCH6)
                    }),
                    (unsafe { (*(this).cast_const()).Center_Coord() }),
                ); }
                __p
            };
        }
        if ((*(*this).Class).IsCraterForming != 0) {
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
                    &raw const (*Map_70_get_mut()),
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
                    &raw const (*Map_70_get_mut()),
                    c2,
                    true,
                )
            });
            if (c3 != 0) && ((unsafe { Random_Pick_44(0, 1) }) == (1)) {
                if !(!(unsafe {
                    CellClass::Cell_Terrain(
                        &raw const (*(unsafe {
                            MapClass::operator_index_4(
                                &raw mut (*Map_70_get_mut()),
                                (unsafe { Coord_Cell_41(c3) }),
                            )
                        })),
                    )
                })
                .is_null())
                {
                    {
                        let mut __p: *mut AnimClass = (AnimClass::operator_new(std::mem::size_of::<AnimClass>()) as *mut AnimClass);
                        if !__p.is_null() { AnimClass::construct_1(
                            __p,
                            AnimType_ANIM_FIRE_SMALL,
                            c3,
                            0_u8,
                            (2 as c_char),
                            false,
                        ); }
                        __p
                    };
                }
            }
            if (c2 != 0) && ((unsafe { Random_Pick_44(0, 1) }) == (1)) {
                if !(!(unsafe {
                    CellClass::Cell_Terrain(
                        &raw const (*(unsafe {
                            MapClass::operator_index_4(
                                &raw mut (*Map_70_get_mut()),
                                (unsafe { Coord_Cell_41(c2) }),
                            )
                        })),
                    )
                })
                .is_null())
                {
                    {
                        let mut __p: *mut AnimClass = (AnimClass::operator_new(std::mem::size_of::<AnimClass>()) as *mut AnimClass);
                        if !__p.is_null() { AnimClass::construct_1(
                            __p,
                            AnimType_ANIM_FIRE_SMALL,
                            c2,
                            0_u8,
                            (2 as c_char),
                            false,
                        ); }
                        __p
                    };
                }
            }
            {
                let mut __p: *mut SmudgeClass = (SmudgeClass::operator_new(std::mem::size_of::<SmudgeClass>()) as *mut SmudgeClass);
                if !__p.is_null() { SmudgeClass::construct_2(__p, SmudgeType_SMUDGE_SCORCH1, c2); }
                __p
            };
            if (c3 != 0) && ((unsafe { Random_Pick_44(0, 1) }) == (1)) {
                if !(!(unsafe {
                    CellClass::Cell_Terrain(
                        &raw const (*(unsafe {
                            MapClass::operator_index_4(
                                &raw mut (*Map_70_get_mut()),
                                (unsafe { Coord_Cell_41(c3) }),
                            )
                        })),
                    )
                })
                .is_null())
                {
                    {
                        let mut __p: *mut AnimClass = (AnimClass::operator_new(std::mem::size_of::<AnimClass>()) as *mut AnimClass);
                        if !__p.is_null() { AnimClass::construct_1(
                            __p,
                            AnimType_ANIM_SMOKE_M,
                            c3,
                            0_u8,
                            (1 as c_char),
                            false,
                        ); }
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
                                            &raw const (*Logic_71_get_mut()),
                                        )
                                    }))
                                {
                                    'for_body: {
                                        let mut obj: *mut ObjectClass = (unsafe {
                                            LogicStub::operator_index(
                                                &raw const (*Logic_71_get_mut()),
                                                index,
                                            )
                                        });
                                        if (((!(obj).is_null())
                                            && (unsafe {
                                                (CNC_IsTechno_RTTI((*obj).RTTI))
                                            }))
                                            && (((unsafe {
                                                TechnoClass::Owner(&raw const (*(obj as *const TechnoClass)))
                                            })
                                                as i32)
                                                == ((*this).OwnerHouse as i32)))
                                            && (!((*obj).IsInLimbo != 0))
                                        {
                                            backup = (obj as *mut TechnoClass);
                                            if (((unsafe {
                                                AbstractClass::What_Am_I(&raw const (*(obj as *const AbstractClass)))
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
                                (building as *mut TechnoClass),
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
                        let mut __p: *mut AnimClass = (AnimClass::operator_new(std::mem::size_of::<AnimClass>()) as *mut AnimClass);
                        if !__p.is_null() { AnimClass::construct_1(
                            __p,
                            AnimType_ANIM_FIRE_SMALL,
                            (unsafe {
                                MapClass::Closest_Free_Spot(
                                    &raw const (*Map_70_get_mut()),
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
                            }) as c_char),
                            false,
                        ); }
                        __p
                    };
                    if ((unsafe { Random_Pick_44(0, 1) }) == (1)) {
                        {
                            let mut __p: *mut AnimClass = (AnimClass::operator_new(std::mem::size_of::<AnimClass>()) as *mut AnimClass);
                            if !__p.is_null() { AnimClass::construct_1(
                                __p,
                                AnimType_ANIM_FIRE_SMALL,
                                (unsafe {
                                    MapClass::Closest_Free_Spot(
                                        &raw const (*Map_70_get_mut()),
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
                                }) as c_char),
                                false,
                            ); }
                            __p
                        };
                    }
                    if ((unsafe { Random_Pick_44(0, 1) }) == (1)) {
                        {
                            let mut __p: *mut AnimClass = (AnimClass::operator_new(std::mem::size_of::<AnimClass>()) as *mut AnimClass);
                            if !__p.is_null() { AnimClass::construct_1(
                                __p,
                                AnimType_ANIM_FIRE_MED,
                                (unsafe {
                                    MapClass::Closest_Free_Spot(
                                        &raw const (*Map_70_get_mut()),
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
                                }) as c_char),
                                false,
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
                        let mut __p: *mut AnimClass = (AnimClass::operator_new(std::mem::size_of::<AnimClass>()) as *mut AnimClass);
                        if !__p.is_null() { AnimClass::construct_1(
                            __p,
                            AnimType_ANIM_FIRE_SMALL,
                            (unsafe { (*(this).cast_const()).Center_Coord() }),
                            0_u8,
                            ((if ((unsafe { Random_Pick_44(0, 1) }) == (1)) {
                                1
                            } else {
                                2
                            }) as c_char),
                            false,
                        ); }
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
pub unsafe fn Chain(this: *mut Self) {
        if (((*(*this).Class).ChainTo as i32) != (AnimType_ANIM_NONE as i32)) {
            (*(&raw const (*this).Class).cast_mut()) =
                (unsafe { AnimTypeClass::As_Reference((*(*this).Class).ChainTo) }).cast_const();
            if ((*(*this).Class).IsNormalized != 0) {
                (unsafe {
                    let _rate: u8 = ((unsafe {
                        OptionsClass::Normalize_Delay(
                            &raw const (*Options_100_get_mut()),
                            ((*(*this).Class).Delay as i32),
                        )
                    }) as u8);
                    StageClass::Set_Rate(&raw mut (*this).Stage, _rate)
                });
            } else {
                (unsafe {
                    let _rate: u8 = (*(*this).Class).Delay;
                    StageClass::Set_Rate(&raw mut (*this).Stage, _rate)
                });
            }
            (unsafe {
                let _stage: i32 = (*(*this).Class).Start;
                StageClass::Set_Stage(&raw mut (*this).Stage, _stage)
            });
        }
    }
pub unsafe fn As_Target(&self) -> u16 {
        return (unsafe {
            Build_Target_8(
                (KindType_KIND_ANIMATION as i32),
                (unsafe {
                    AnimPoolClass::ID(
                        &raw const (*Anims_92_get_mut()),
                        (self as *const AnimClass),
                    )
                }),
            )
        });
    }
pub unsafe fn Adjust_Coord(this: *mut Self, mut coord: u32) -> u32 {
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
pub unsafe fn Detach(&mut self, target: u16, all: bool) {
        if all {
            if (!(self.VirtualAnim).is_null())
                && (((unsafe { (*(self.VirtualAnim).cast_const()).As_Target() }) as i32)
                    == (target as i32))
            {
                self.VirtualAnim = std::ptr::null_mut();
                if (((self.AnimFlags >> 3) & 1) != 0) {
                    (self).AnimFlags = ((self).AnimFlags & !1_u32) | (((((true as u32)) as u32) & 1) << 0);
                }
            }
            if (!(self.Object).is_null())
                && (((unsafe { AbstractClass::As_Target(&raw const (*(self.Object as *const AbstractClass))) }) as i32)
                    == (target as i32))
            {
                (unsafe {
                    let _object: *const ObjectClass = (self as *mut AnimClass) as *const ObjectClass;
                    let _layer: LayerType = (unsafe { self.In_Which_Layer() });
                    MapClass::Remove(
                        &raw mut (*Map_70_get_mut()),
                        _object,
                        _layer,
                    )
                });
                self.Object = std::ptr::null_mut();
                (self).AnimFlags = ((self).AnimFlags & !1_u32) | (((((true as u32)) as u32) & 1) << 0);
            }
        }
    }
pub unsafe fn Set_Owner(&mut self, owner: HousesType) {
        self.OwnerHouse = owner;
        if !((self.VirtualAnim).is_null()) {
            (unsafe { (*self.VirtualAnim).Set_Owner(owner) });
        }
    }
pub unsafe fn Set_Visible_Flags(this: *mut Self, mut flags: u32) {
        (*this).VisibleFlags = flags;
        if !(((*this).VirtualAnim).is_null()) {
            (unsafe { AnimClass::Set_Visible_Flags(&raw mut (*(*this).VirtualAnim), flags) });
        }
    }
pub unsafe fn Code_Pointers(&mut self) {}
pub unsafe fn Decode_Pointers(&mut self) {}
pub unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_ANIM;
    }
pub unsafe fn Owner(&self) -> HousesType {
        return self.OwnerHouse;
    }
pub unsafe fn Can_Place_Here(&self, _a0: u32) -> bool {
        return true;
    }
pub unsafe fn Class_Of(&self) -> *const ObjectTypeClass {
        return &(*self.Class) as *const AnimTypeClass as *const ObjectTypeClass;
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _simple_105_SyncCell<T>(T);
impl<T> std::ops::Deref for _simple_105_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _simple_105_SyncCell<T> {}
unsafe impl<T> Send for _simple_105_SyncCell<T> {}

pub unsafe fn __static_init__simple_105() -> _simple_105_SyncCell<[i16; 1]> {
    _simple_105_SyncCell(unsafe {  [32767_i16]
    })
}

/// The static, initialised exactly once.
pub static _simple_105: std::sync::OnceLock<_simple_105_SyncCell<[i16; 1]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _simple_105_get() -> &'static [i16; 1] {
    &_simple_105.get_or_init(|| unsafe { __static_init__simple_105() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _simple_105_get_mut() -> &'static mut [i16; 1] {
    let cell = _simple_105.get_or_init(|| unsafe { __static_init__simple_105() });
    &mut (*(cell as *const _simple_105_SyncCell<[i16; 1]> as *mut _simple_105_SyncCell<[i16; 1]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OverlapN_106_SyncCell<T>(T);
impl<T> std::ops::Deref for OverlapN_106_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OverlapN_106_SyncCell<T> {}
unsafe impl<T> Send for OverlapN_106_SyncCell<T> {}

pub unsafe fn __static_init_OverlapN_106() -> OverlapN_106_SyncCell<[i16; 8]> {
    OverlapN_106_SyncCell(unsafe {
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

    })
}

/// The static, initialised exactly once.
pub static OverlapN_106: std::sync::OnceLock<OverlapN_106_SyncCell<[i16; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OverlapN_106_get() -> &'static [i16; 8] {
    &OverlapN_106.get_or_init(|| unsafe { __static_init_OverlapN_106() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OverlapN_106_get_mut() -> &'static mut [i16; 8] {
    let cell = OverlapN_106.get_or_init(|| unsafe { __static_init_OverlapN_106() });
    &mut (*(cell as *const OverlapN_106_SyncCell<[i16; 8]> as *mut OverlapN_106_SyncCell<[i16; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OverlapNW_107_SyncCell<T>(T);
impl<T> std::ops::Deref for OverlapNW_107_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OverlapNW_107_SyncCell<T> {}
unsafe impl<T> Send for OverlapNW_107_SyncCell<T> {}

pub unsafe fn __static_init_OverlapNW_107() -> OverlapNW_107_SyncCell<[i16; 8]> {
    OverlapNW_107_SyncCell(unsafe {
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

    })
}

/// The static, initialised exactly once.
pub static OverlapNW_107: std::sync::OnceLock<OverlapNW_107_SyncCell<[i16; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OverlapNW_107_get() -> &'static [i16; 8] {
    &OverlapNW_107.get_or_init(|| unsafe { __static_init_OverlapNW_107() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OverlapNW_107_get_mut() -> &'static mut [i16; 8] {
    let cell = OverlapNW_107.get_or_init(|| unsafe { __static_init_OverlapNW_107() });
    &mut (*(cell as *const OverlapNW_107_SyncCell<[i16; 8]> as *mut OverlapNW_107_SyncCell<[i16; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OverlapW_108_SyncCell<T>(T);
impl<T> std::ops::Deref for OverlapW_108_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OverlapW_108_SyncCell<T> {}
unsafe impl<T> Send for OverlapW_108_SyncCell<T> {}

pub unsafe fn __static_init_OverlapW_108() -> OverlapW_108_SyncCell<[i16; 6]> {
    OverlapW_108_SyncCell(unsafe {
    [
        0_i16,
        (-1_i32 as i16),
        (-2_i32 as i16),
        (-((64) + (1)) as i16),
        (-((64) + (2)) as i16),
        32767_i16,
    ]

    })
}

/// The static, initialised exactly once.
pub static OverlapW_108: std::sync::OnceLock<OverlapW_108_SyncCell<[i16; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OverlapW_108_get() -> &'static [i16; 6] {
    &OverlapW_108.get_or_init(|| unsafe { __static_init_OverlapW_108() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OverlapW_108_get_mut() -> &'static mut [i16; 6] {
    let cell = OverlapW_108.get_or_init(|| unsafe { __static_init_OverlapW_108() });
    &mut (*(cell as *const OverlapW_108_SyncCell<[i16; 6]> as *mut OverlapW_108_SyncCell<[i16; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OverlapSW_109_SyncCell<T>(T);
impl<T> std::ops::Deref for OverlapSW_109_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OverlapSW_109_SyncCell<T> {}
unsafe impl<T> Send for OverlapSW_109_SyncCell<T> {}

pub unsafe fn __static_init_OverlapSW_109() -> OverlapSW_109_SyncCell<[i16; 8]> {
    OverlapSW_109_SyncCell(unsafe {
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

    })
}

/// The static, initialised exactly once.
pub static OverlapSW_109: std::sync::OnceLock<OverlapSW_109_SyncCell<[i16; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OverlapSW_109_get() -> &'static [i16; 8] {
    &OverlapSW_109.get_or_init(|| unsafe { __static_init_OverlapSW_109() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OverlapSW_109_get_mut() -> &'static mut [i16; 8] {
    let cell = OverlapSW_109.get_or_init(|| unsafe { __static_init_OverlapSW_109() });
    &mut (*(cell as *const OverlapSW_109_SyncCell<[i16; 8]> as *mut OverlapSW_109_SyncCell<[i16; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OverlapS_110_SyncCell<T>(T);
impl<T> std::ops::Deref for OverlapS_110_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OverlapS_110_SyncCell<T> {}
unsafe impl<T> Send for OverlapS_110_SyncCell<T> {}

pub unsafe fn __static_init_OverlapS_110() -> OverlapS_110_SyncCell<[i16; 8]> {
    OverlapS_110_SyncCell(unsafe {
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

    })
}

/// The static, initialised exactly once.
pub static OverlapS_110: std::sync::OnceLock<OverlapS_110_SyncCell<[i16; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OverlapS_110_get() -> &'static [i16; 8] {
    &OverlapS_110.get_or_init(|| unsafe { __static_init_OverlapS_110() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OverlapS_110_get_mut() -> &'static mut [i16; 8] {
    let cell = OverlapS_110.get_or_init(|| unsafe { __static_init_OverlapS_110() });
    &mut (*(cell as *const OverlapS_110_SyncCell<[i16; 8]> as *mut OverlapS_110_SyncCell<[i16; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OverlapSE_111_SyncCell<T>(T);
impl<T> std::ops::Deref for OverlapSE_111_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OverlapSE_111_SyncCell<T> {}
unsafe impl<T> Send for OverlapSE_111_SyncCell<T> {}

pub unsafe fn __static_init_OverlapSE_111() -> OverlapSE_111_SyncCell<[i16; 8]> {
    OverlapSE_111_SyncCell(unsafe {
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

    })
}

/// The static, initialised exactly once.
pub static OverlapSE_111: std::sync::OnceLock<OverlapSE_111_SyncCell<[i16; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OverlapSE_111_get() -> &'static [i16; 8] {
    &OverlapSE_111.get_or_init(|| unsafe { __static_init_OverlapSE_111() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OverlapSE_111_get_mut() -> &'static mut [i16; 8] {
    let cell = OverlapSE_111.get_or_init(|| unsafe { __static_init_OverlapSE_111() });
    &mut (*(cell as *const OverlapSE_111_SyncCell<[i16; 8]> as *mut OverlapSE_111_SyncCell<[i16; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OverlapE_112_SyncCell<T>(T);
impl<T> std::ops::Deref for OverlapE_112_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OverlapE_112_SyncCell<T> {}
unsafe impl<T> Send for OverlapE_112_SyncCell<T> {}

pub unsafe fn __static_init_OverlapE_112() -> OverlapE_112_SyncCell<[i16; 6]> {
    OverlapE_112_SyncCell(unsafe {
    [
        0_i16,
        1_i16,
        2_i16,
        (-((64) - (1)) as i16),
        (-((64) - (2)) as i16),
        32767_i16,
    ]

    })
}

/// The static, initialised exactly once.
pub static OverlapE_112: std::sync::OnceLock<OverlapE_112_SyncCell<[i16; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OverlapE_112_get() -> &'static [i16; 6] {
    &OverlapE_112.get_or_init(|| unsafe { __static_init_OverlapE_112() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OverlapE_112_get_mut() -> &'static mut [i16; 6] {
    let cell = OverlapE_112.get_or_init(|| unsafe { __static_init_OverlapE_112() });
    &mut (*(cell as *const OverlapE_112_SyncCell<[i16; 6]> as *mut OverlapE_112_SyncCell<[i16; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OverlapNE_113_SyncCell<T>(T);
impl<T> std::ops::Deref for OverlapNE_113_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OverlapNE_113_SyncCell<T> {}
unsafe impl<T> Send for OverlapNE_113_SyncCell<T> {}

pub unsafe fn __static_init_OverlapNE_113() -> OverlapNE_113_SyncCell<[i16; 8]> {
    OverlapNE_113_SyncCell(unsafe {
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

    })
}

/// The static, initialised exactly once.
pub static OverlapNE_113: std::sync::OnceLock<OverlapNE_113_SyncCell<[i16; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OverlapNE_113_get() -> &'static [i16; 8] {
    &OverlapNE_113.get_or_init(|| unsafe { __static_init_OverlapNE_113() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OverlapNE_113_get_mut() -> &'static mut [i16; 8] {
    let cell = OverlapNE_113.get_or_init(|| unsafe { __static_init_OverlapNE_113() });
    &mut (*(cell as *const OverlapNE_113_SyncCell<[i16; 8]> as *mut OverlapNE_113_SyncCell<[i16; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OverlapIon_114_SyncCell<T>(T);
impl<T> std::ops::Deref for OverlapIon_114_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OverlapIon_114_SyncCell<T> {}
unsafe impl<T> Send for OverlapIon_114_SyncCell<T> {}

pub unsafe fn __static_init_OverlapIon_114() -> OverlapIon_114_SyncCell<[i16; 25]> {
    OverlapIon_114_SyncCell(unsafe {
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

    })
}

/// The static, initialised exactly once.
pub static OverlapIon_114: std::sync::OnceLock<OverlapIon_114_SyncCell<[i16; 25]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OverlapIon_114_get() -> &'static [i16; 25] {
    &OverlapIon_114.get_or_init(|| unsafe { __static_init_OverlapIon_114() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OverlapIon_114_get_mut() -> &'static mut [i16; 25] {
    let cell = OverlapIon_114.get_or_init(|| unsafe { __static_init_OverlapIon_114() });
    &mut (*(cell as *const OverlapIon_114_SyncCell<[i16; 25]> as *mut OverlapIon_114_SyncCell<[i16; 25]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OverlapAtom_115_SyncCell<T>(T);
impl<T> std::ops::Deref for OverlapAtom_115_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OverlapAtom_115_SyncCell<T> {}
unsafe impl<T> Send for OverlapAtom_115_SyncCell<T> {}

pub unsafe fn __static_init_OverlapAtom_115() -> OverlapAtom_115_SyncCell<[i16; 16]> {
    OverlapAtom_115_SyncCell(unsafe {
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

    })
}

/// The static, initialised exactly once.
pub static OverlapAtom_115: std::sync::OnceLock<OverlapAtom_115_SyncCell<[i16; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OverlapAtom_115_get() -> &'static [i16; 16] {
    &OverlapAtom_115.get_or_init(|| unsafe { __static_init_OverlapAtom_115() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OverlapAtom_115_get_mut() -> &'static mut [i16; 16] {
    let cell = OverlapAtom_115.get_or_init(|| unsafe { __static_init_OverlapAtom_115() });
    &mut (*(cell as *const OverlapAtom_115_SyncCell<[i16; 16]> as *mut OverlapAtom_115_SyncCell<[i16; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OverlapFlag_116_SyncCell<T>(T);
impl<T> std::ops::Deref for OverlapFlag_116_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OverlapFlag_116_SyncCell<T> {}
unsafe impl<T> Send for OverlapFlag_116_SyncCell<T> {}

pub unsafe fn __static_init_OverlapFlag_116() -> OverlapFlag_116_SyncCell<[i16; 7]> {
    OverlapFlag_116_SyncCell(unsafe {
    [
        0_i16,
        1_i16,
        (-64_i32 as i16),
        (-((64) - (1)) as i16),
        64_i16,
        (((64) + (1)) as i16),
        32767_i16,
    ]

    })
}

/// The static, initialised exactly once.
pub static OverlapFlag_116: std::sync::OnceLock<OverlapFlag_116_SyncCell<[i16; 7]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OverlapFlag_116_get() -> &'static [i16; 7] {
    &OverlapFlag_116.get_or_init(|| unsafe { __static_init_OverlapFlag_116() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OverlapFlag_116_get_mut() -> &'static mut [i16; 7] {
    let cell = OverlapFlag_116.get_or_init(|| unsafe { __static_init_OverlapFlag_116() });
    &mut (*(cell as *const OverlapFlag_116_SyncCell<[i16; 7]> as *mut OverlapFlag_116_SyncCell<[i16; 7]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VTable_101_SyncCell<T>(T);
impl<T> std::ops::Deref for VTable_101_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VTable_101_SyncCell<T> {}
unsafe impl<T> Send for VTable_101_SyncCell<T> {}

pub unsafe fn __static_init_VTable_101() -> VTable_101_SyncCell<*mut c_void> {
    VTable_101_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static VTable_101: std::sync::OnceLock<VTable_101_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VTable_101_get() -> &'static *mut c_void {
    &VTable_101.get_or_init(|| unsafe { __static_init_VTable_101() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VTable_101_get_mut() -> &'static mut *mut c_void {
    let cell = VTable_101.get_or_init(|| unsafe { __static_init_VTable_101() });
    &mut (*(cell as *const VTable_101_SyncCell<*mut c_void> as *mut VTable_101_SyncCell<*mut c_void>)).0
}
pub unsafe fn Shorten_Attached_Anims_120(mut obj: *mut ObjectClass) {
    if !(obj).is_null() {
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    AnimPoolClass::Count(
                        &raw const (*Anims_92_get_mut()),
                    )
                }))
            {
                'for_body: {
                    let anim: *mut AnimClass = &mut (*(unsafe {
                        AnimPoolClass::Ptr(
                            &raw const (*Anims_92_get_mut()),
                            index,
                        )
                    }));
                    if (((*anim).Object) == (obj)) {
                        (*anim).Loops = (0 as c_char);
                    }
                }
                index.postfix_inc();
            }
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

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Session_1_SyncCell<T>(T);
impl<T> std::ops::Deref for Session_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Session_1_SyncCell<T> {}
unsafe impl<T> Send for Session_1_SyncCell<T> {}

pub unsafe fn __static_init_Session_1() -> Session_1_SyncCell<SessionStub> {
    Session_1_SyncCell(unsafe {
    {
        let mut __v: SessionStub = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Session_1: std::sync::OnceLock<Session_1_SyncCell<SessionStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Session_1_get() -> &'static SessionStub {
    &Session_1.get_or_init(|| unsafe { __static_init_Session_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Session_1_get_mut() -> &'static mut SessionStub {
    let cell = Session_1.get_or_init(|| unsafe { __static_init_Session_1() });
    &mut (*(cell as *const Session_1_SyncCell<SessionStub> as *mut Session_1_SyncCell<SessionStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Frame_63_SyncCell<T>(T);
impl<T> std::ops::Deref for Frame_63_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Frame_63_SyncCell<T> {}
unsafe impl<T> Send for Frame_63_SyncCell<T> {}

pub unsafe fn __static_init_Frame_63() -> Frame_63_SyncCell<i32> {
    Frame_63_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Frame_63: std::sync::OnceLock<Frame_63_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Frame_63_get() -> &'static i32 {
    &Frame_63.get_or_init(|| unsafe { __static_init_Frame_63() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Frame_63_get_mut() -> &'static mut i32 {
    let cell = Frame_63.get_or_init(|| unsafe { __static_init_Frame_63() });
    &mut (*(cell as *const Frame_63_SyncCell<i32> as *mut Frame_63_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameActive_64_SyncCell<T>(T);
impl<T> std::ops::Deref for GameActive_64_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameActive_64_SyncCell<T> {}
unsafe impl<T> Send for GameActive_64_SyncCell<T> {}

pub unsafe fn __static_init_GameActive_64() -> GameActive_64_SyncCell<bool> {
    GameActive_64_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static GameActive_64: std::sync::OnceLock<GameActive_64_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameActive_64_get() -> &'static bool {
    &GameActive_64.get_or_init(|| unsafe { __static_init_GameActive_64() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameActive_64_get_mut() -> &'static mut bool {
    let cell = GameActive_64.get_or_init(|| unsafe { __static_init_GameActive_64() });
    &mut (*(cell as *const GameActive_64_SyncCell<bool> as *mut GameActive_64_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioInit_65_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioInit_65_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioInit_65_SyncCell<T> {}
unsafe impl<T> Send for ScenarioInit_65_SyncCell<T> {}

pub unsafe fn __static_init_ScenarioInit_65() -> ScenarioInit_65_SyncCell<i32> {
    ScenarioInit_65_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ScenarioInit_65: std::sync::OnceLock<ScenarioInit_65_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_65_get() -> &'static i32 {
    &ScenarioInit_65.get_or_init(|| unsafe { __static_init_ScenarioInit_65() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_65_get_mut() -> &'static mut i32 {
    let cell = ScenarioInit_65.get_or_init(|| unsafe { __static_init_ScenarioInit_65() });
    &mut (*(cell as *const ScenarioInit_65_SyncCell<i32> as *mut ScenarioInit_65_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RandomPickCalls_43_SyncCell<T>(T);
impl<T> std::ops::Deref for RandomPickCalls_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RandomPickCalls_43_SyncCell<T> {}
unsafe impl<T> Send for RandomPickCalls_43_SyncCell<T> {}

pub unsafe fn __static_init_RandomPickCalls_43() -> RandomPickCalls_43_SyncCell<i32> {
    RandomPickCalls_43_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static RandomPickCalls_43: std::sync::OnceLock<RandomPickCalls_43_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RandomPickCalls_43_get() -> &'static i32 {
    &RandomPickCalls_43.get_or_init(|| unsafe { __static_init_RandomPickCalls_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RandomPickCalls_43_get_mut() -> &'static mut i32 {
    let cell = RandomPickCalls_43.get_or_init(|| unsafe { __static_init_RandomPickCalls_43() });
    &mut (*(cell as *const RandomPickCalls_43_SyncCell<i32> as *mut RandomPickCalls_43_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameToPlay_0_SyncCell<T>(T);
impl<T> std::ops::Deref for GameToPlay_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameToPlay_0_SyncCell<T> {}
unsafe impl<T> Send for GameToPlay_0_SyncCell<T> {}

pub unsafe fn __static_init_GameToPlay_0() -> GameToPlay_0_SyncCell<i32> {
    GameToPlay_0_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static GameToPlay_0: std::sync::OnceLock<GameToPlay_0_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameToPlay_0_get() -> &'static i32 {
    &GameToPlay_0.get_or_init(|| unsafe { __static_init_GameToPlay_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameToPlay_0_get_mut() -> &'static mut i32 {
    let cell = GameToPlay_0.get_or_init(|| unsafe { __static_init_GameToPlay_0() });
    &mut (*(cell as *const GameToPlay_0_SyncCell<i32> as *mut GameToPlay_0_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WhitePaletteStorage_125_SyncCell<T>(T);
impl<T> std::ops::Deref for WhitePaletteStorage_125_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WhitePaletteStorage_125_SyncCell<T> {}
unsafe impl<T> Send for WhitePaletteStorage_125_SyncCell<T> {}

pub unsafe fn __static_init_WhitePaletteStorage_125() -> WhitePaletteStorage_125_SyncCell<[u8; 4]> {
    WhitePaletteStorage_125_SyncCell(unsafe {  [0_u8; 4]
    })
}

/// The static, initialised exactly once.
pub static WhitePaletteStorage_125: std::sync::OnceLock<WhitePaletteStorage_125_SyncCell<[u8; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WhitePaletteStorage_125_get() -> &'static [u8; 4] {
    &WhitePaletteStorage_125.get_or_init(|| unsafe { __static_init_WhitePaletteStorage_125() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WhitePaletteStorage_125_get_mut() -> &'static mut [u8; 4] {
    let cell = WhitePaletteStorage_125.get_or_init(|| unsafe { __static_init_WhitePaletteStorage_125() });
    &mut (*(cell as *const WhitePaletteStorage_125_SyncCell<[u8; 4]> as *mut WhitePaletteStorage_125_SyncCell<[u8; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GamePaletteStorage_126_SyncCell<T>(T);
impl<T> std::ops::Deref for GamePaletteStorage_126_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GamePaletteStorage_126_SyncCell<T> {}
unsafe impl<T> Send for GamePaletteStorage_126_SyncCell<T> {}

pub unsafe fn __static_init_GamePaletteStorage_126() -> GamePaletteStorage_126_SyncCell<[u8; 4]> {
    GamePaletteStorage_126_SyncCell(unsafe {  [0_u8; 4]
    })
}

/// The static, initialised exactly once.
pub static GamePaletteStorage_126: std::sync::OnceLock<GamePaletteStorage_126_SyncCell<[u8; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GamePaletteStorage_126_get() -> &'static [u8; 4] {
    &GamePaletteStorage_126.get_or_init(|| unsafe { __static_init_GamePaletteStorage_126() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GamePaletteStorage_126_get_mut() -> &'static mut [u8; 4] {
    let cell = GamePaletteStorage_126.get_or_init(|| unsafe { __static_init_GamePaletteStorage_126() });
    &mut (*(cell as *const GamePaletteStorage_126_SyncCell<[u8; 4]> as *mut GamePaletteStorage_126_SyncCell<[u8; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WhitePalette_72_SyncCell<T>(T);
impl<T> std::ops::Deref for WhitePalette_72_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WhitePalette_72_SyncCell<T> {}
unsafe impl<T> Send for WhitePalette_72_SyncCell<T> {}

pub unsafe fn __static_init_WhitePalette_72() -> WhitePalette_72_SyncCell<*const c_void> {
    WhitePalette_72_SyncCell(unsafe {
        ((*WhitePaletteStorage_125_get_mut()).as_mut_ptr()
            as *const c_void)

    })
}

/// The static, initialised exactly once.
pub static WhitePalette_72: std::sync::OnceLock<WhitePalette_72_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WhitePalette_72_get() -> &'static *const c_void {
    &WhitePalette_72.get_or_init(|| unsafe { __static_init_WhitePalette_72() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WhitePalette_72_get_mut() -> &'static mut *const c_void {
    let cell = WhitePalette_72.get_or_init(|| unsafe { __static_init_WhitePalette_72() });
    &mut (*(cell as *const WhitePalette_72_SyncCell<*const c_void> as *mut WhitePalette_72_SyncCell<*const c_void>)).0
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

pub unsafe fn __static_init_GamePalette_73() -> GamePalette_73_SyncCell<*const c_void> {
    GamePalette_73_SyncCell(unsafe {
        ((*GamePaletteStorage_126_get_mut()).as_mut_ptr()
            as *const c_void)

    })
}

/// The static, initialised exactly once.
pub static GamePalette_73: std::sync::OnceLock<GamePalette_73_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_73_get() -> &'static *const c_void {
    &GamePalette_73.get_or_init(|| unsafe { __static_init_GamePalette_73() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_73_get_mut() -> &'static mut *const c_void {
    let cell = GamePalette_73.get_or_init(|| unsafe { __static_init_GamePalette_73() });
    &mut (*(cell as *const GamePalette_73_SyncCell<*const c_void> as *mut GamePalette_73_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FadeCalls_89_SyncCell<T>(T);
impl<T> std::ops::Deref for FadeCalls_89_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FadeCalls_89_SyncCell<T> {}
unsafe impl<T> Send for FadeCalls_89_SyncCell<T> {}

pub unsafe fn __static_init_FadeCalls_89() -> FadeCalls_89_SyncCell<i32> {
    FadeCalls_89_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static FadeCalls_89: std::sync::OnceLock<FadeCalls_89_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FadeCalls_89_get() -> &'static i32 {
    &FadeCalls_89.get_or_init(|| unsafe { __static_init_FadeCalls_89() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FadeCalls_89_get_mut() -> &'static mut i32 {
    let cell = FadeCalls_89.get_or_init(|| unsafe { __static_init_FadeCalls_89() });
    &mut (*(cell as *const FadeCalls_89_SyncCell<i32> as *mut FadeCalls_89_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FadeLastPalette_90_SyncCell<T>(T);
impl<T> std::ops::Deref for FadeLastPalette_90_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FadeLastPalette_90_SyncCell<T> {}
unsafe impl<T> Send for FadeLastPalette_90_SyncCell<T> {}

pub unsafe fn __static_init_FadeLastPalette_90() -> FadeLastPalette_90_SyncCell<*const c_void> {
    FadeLastPalette_90_SyncCell(unsafe {  std::ptr::null()
    })
}

/// The static, initialised exactly once.
pub static FadeLastPalette_90: std::sync::OnceLock<FadeLastPalette_90_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FadeLastPalette_90_get() -> &'static *const c_void {
    &FadeLastPalette_90.get_or_init(|| unsafe { __static_init_FadeLastPalette_90() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FadeLastPalette_90_get_mut() -> &'static mut *const c_void {
    let cell = FadeLastPalette_90.get_or_init(|| unsafe { __static_init_FadeLastPalette_90() });
    &mut (*(cell as *const FadeLastPalette_90_SyncCell<*const c_void> as *mut FadeLastPalette_90_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FadeLastTicks_91_SyncCell<T>(T);
impl<T> std::ops::Deref for FadeLastTicks_91_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FadeLastTicks_91_SyncCell<T> {}
unsafe impl<T> Send for FadeLastTicks_91_SyncCell<T> {}

pub unsafe fn __static_init_FadeLastTicks_91() -> FadeLastTicks_91_SyncCell<i32> {
    FadeLastTicks_91_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static FadeLastTicks_91: std::sync::OnceLock<FadeLastTicks_91_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FadeLastTicks_91_get() -> &'static i32 {
    &FadeLastTicks_91.get_or_init(|| unsafe { __static_init_FadeLastTicks_91() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FadeLastTicks_91_get_mut() -> &'static mut i32 {
    let cell = FadeLastTicks_91.get_or_init(|| unsafe { __static_init_FadeLastTicks_91() });
    &mut (*(cell as *const FadeLastTicks_91_SyncCell<i32> as *mut FadeLastTicks_91_SyncCell<i32>)).0
}
pub unsafe fn Fade_Palette_To_122(
    mut palette: *const c_void,
    mut ticks: i32,
    mut adj: *const c_void,
) {
    (*FadeCalls_89_get_mut()).postfix_inc();
    (*FadeLastPalette_90_get_mut()) = palette;
    (*FadeLastTicks_91_get_mut()) = ticks;
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerPtr_66_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerPtr_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerPtr_66_SyncCell<T> {}
unsafe impl<T> Send for PlayerPtr_66_SyncCell<T> {}

pub unsafe fn __static_init_PlayerPtr_66() -> PlayerPtr_66_SyncCell<*mut HouseClass> {
    PlayerPtr_66_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static PlayerPtr_66: std::sync::OnceLock<PlayerPtr_66_SyncCell<*mut HouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_66_get() -> &'static *mut HouseClass {
    &PlayerPtr_66.get_or_init(|| unsafe { __static_init_PlayerPtr_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_66_get_mut() -> &'static mut *mut HouseClass {
    let cell = PlayerPtr_66.get_or_init(|| unsafe { __static_init_PlayerPtr_66() });
    &mut (*(cell as *const PlayerPtr_66_SyncCell<*mut HouseClass> as *mut PlayerPtr_66_SyncCell<*mut HouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Map_70_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_70_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_70_SyncCell<T> {}
unsafe impl<T> Send for Map_70_SyncCell<T> {}

pub unsafe fn __static_init_Map_70() -> Map_70_SyncCell<MapClass> {
    Map_70_SyncCell(unsafe {
    {
        let mut __v: MapClass = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Map_70: std::sync::OnceLock<Map_70_SyncCell<MapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_70_get() -> &'static MapClass {
    &Map_70.get_or_init(|| unsafe { __static_init_Map_70() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_70_get_mut() -> &'static mut MapClass {
    let cell = Map_70.get_or_init(|| unsafe { __static_init_Map_70() });
    &mut (*(cell as *const Map_70_SyncCell<MapClass> as *mut Map_70_SyncCell<MapClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Logic_71_SyncCell<T>(T);
impl<T> std::ops::Deref for Logic_71_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Logic_71_SyncCell<T> {}
unsafe impl<T> Send for Logic_71_SyncCell<T> {}

pub unsafe fn __static_init_Logic_71() -> Logic_71_SyncCell<LogicStub> {
    Logic_71_SyncCell(unsafe {
    {
        let mut __v: LogicStub = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Logic_71: std::sync::OnceLock<Logic_71_SyncCell<LogicStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Logic_71_get() -> &'static LogicStub {
    &Logic_71.get_or_init(|| unsafe { __static_init_Logic_71() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Logic_71_get_mut() -> &'static mut LogicStub {
    let cell = Logic_71.get_or_init(|| unsafe { __static_init_Logic_71() });
    &mut (*(cell as *const Logic_71_SyncCell<LogicStub> as *mut Logic_71_SyncCell<LogicStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubMapCells_69_SyncCell<T>(T);
impl<T> std::ops::Deref for StubMapCells_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubMapCells_69_SyncCell<T> {}
unsafe impl<T> Send for StubMapCells_69_SyncCell<T> {}

pub unsafe fn __static_init_StubMapCells_69() -> StubMapCells_69_SyncCell<Box<[CellClass]>> {
    StubMapCells_69_SyncCell(vec![CellClass::default(); 4096].into_boxed_slice())
}

/// The static, initialised exactly once.
pub static StubMapCells_69: std::sync::OnceLock<StubMapCells_69_SyncCell<Box<[CellClass]>>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubMapCells_69_get() -> &'static [CellClass] {
    &StubMapCells_69.get_or_init(|| unsafe { __static_init_StubMapCells_69() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubMapCells_69_get_mut() -> &'static mut [CellClass] {
    let cell = StubMapCells_69.get_or_init(|| unsafe { __static_init_StubMapCells_69() });
    &mut (*(cell as *const StubMapCells_69_SyncCell<Box<[CellClass]>> as *mut StubMapCells_69_SyncCell<Box<[CellClass]>>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawShapeCalls_74_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawShapeCalls_74_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawShapeCalls_74_SyncCell<T> {}
unsafe impl<T> Send for DrawShapeCalls_74_SyncCell<T> {}

pub unsafe fn __static_init_DrawShapeCalls_74() -> DrawShapeCalls_74_SyncCell<i32> {
    DrawShapeCalls_74_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static DrawShapeCalls_74: std::sync::OnceLock<DrawShapeCalls_74_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeCalls_74_get() -> &'static i32 {
    &DrawShapeCalls_74.get_or_init(|| unsafe { __static_init_DrawShapeCalls_74() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeCalls_74_get_mut() -> &'static mut i32 {
    let cell = DrawShapeCalls_74.get_or_init(|| unsafe { __static_init_DrawShapeCalls_74() });
    &mut (*(cell as *const DrawShapeCalls_74_SyncCell<i32> as *mut DrawShapeCalls_74_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawShapeLastX_75_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawShapeLastX_75_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawShapeLastX_75_SyncCell<T> {}
unsafe impl<T> Send for DrawShapeLastX_75_SyncCell<T> {}

pub unsafe fn __static_init_DrawShapeLastX_75() -> DrawShapeLastX_75_SyncCell<i32> {
    DrawShapeLastX_75_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static DrawShapeLastX_75: std::sync::OnceLock<DrawShapeLastX_75_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastX_75_get() -> &'static i32 {
    &DrawShapeLastX_75.get_or_init(|| unsafe { __static_init_DrawShapeLastX_75() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastX_75_get_mut() -> &'static mut i32 {
    let cell = DrawShapeLastX_75.get_or_init(|| unsafe { __static_init_DrawShapeLastX_75() });
    &mut (*(cell as *const DrawShapeLastX_75_SyncCell<i32> as *mut DrawShapeLastX_75_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawShapeLastY_76_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawShapeLastY_76_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawShapeLastY_76_SyncCell<T> {}
unsafe impl<T> Send for DrawShapeLastY_76_SyncCell<T> {}

pub unsafe fn __static_init_DrawShapeLastY_76() -> DrawShapeLastY_76_SyncCell<i32> {
    DrawShapeLastY_76_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static DrawShapeLastY_76: std::sync::OnceLock<DrawShapeLastY_76_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastY_76_get() -> &'static i32 {
    &DrawShapeLastY_76.get_or_init(|| unsafe { __static_init_DrawShapeLastY_76() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastY_76_get_mut() -> &'static mut i32 {
    let cell = DrawShapeLastY_76.get_or_init(|| unsafe { __static_init_DrawShapeLastY_76() });
    &mut (*(cell as *const DrawShapeLastY_76_SyncCell<i32> as *mut DrawShapeLastY_76_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawShapeLastNum_77_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawShapeLastNum_77_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawShapeLastNum_77_SyncCell<T> {}
unsafe impl<T> Send for DrawShapeLastNum_77_SyncCell<T> {}

pub unsafe fn __static_init_DrawShapeLastNum_77() -> DrawShapeLastNum_77_SyncCell<i32> {
    DrawShapeLastNum_77_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static DrawShapeLastNum_77: std::sync::OnceLock<DrawShapeLastNum_77_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastNum_77_get() -> &'static i32 {
    &DrawShapeLastNum_77.get_or_init(|| unsafe { __static_init_DrawShapeLastNum_77() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastNum_77_get_mut() -> &'static mut i32 {
    let cell = DrawShapeLastNum_77.get_or_init(|| unsafe { __static_init_DrawShapeLastNum_77() });
    &mut (*(cell as *const DrawShapeLastNum_77_SyncCell<i32> as *mut DrawShapeLastNum_77_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawShapeLastWindow_78_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawShapeLastWindow_78_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawShapeLastWindow_78_SyncCell<T> {}
unsafe impl<T> Send for DrawShapeLastWindow_78_SyncCell<T> {}

pub unsafe fn __static_init_DrawShapeLastWindow_78() -> DrawShapeLastWindow_78_SyncCell<i32> {
    DrawShapeLastWindow_78_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static DrawShapeLastWindow_78: std::sync::OnceLock<DrawShapeLastWindow_78_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastWindow_78_get() -> &'static i32 {
    &DrawShapeLastWindow_78.get_or_init(|| unsafe { __static_init_DrawShapeLastWindow_78() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastWindow_78_get_mut() -> &'static mut i32 {
    let cell = DrawShapeLastWindow_78.get_or_init(|| unsafe { __static_init_DrawShapeLastWindow_78() });
    &mut (*(cell as *const DrawShapeLastWindow_78_SyncCell<i32> as *mut DrawShapeLastWindow_78_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawShapeLastFlags_79_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawShapeLastFlags_79_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawShapeLastFlags_79_SyncCell<T> {}
unsafe impl<T> Send for DrawShapeLastFlags_79_SyncCell<T> {}

pub unsafe fn __static_init_DrawShapeLastFlags_79() -> DrawShapeLastFlags_79_SyncCell<i32> {
    DrawShapeLastFlags_79_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static DrawShapeLastFlags_79: std::sync::OnceLock<DrawShapeLastFlags_79_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastFlags_79_get() -> &'static i32 {
    &DrawShapeLastFlags_79.get_or_init(|| unsafe { __static_init_DrawShapeLastFlags_79() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastFlags_79_get_mut() -> &'static mut i32 {
    let cell = DrawShapeLastFlags_79.get_or_init(|| unsafe { __static_init_DrawShapeLastFlags_79() });
    &mut (*(cell as *const DrawShapeLastFlags_79_SyncCell<i32> as *mut DrawShapeLastFlags_79_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawShapeLastShape_80_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawShapeLastShape_80_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawShapeLastShape_80_SyncCell<T> {}
unsafe impl<T> Send for DrawShapeLastShape_80_SyncCell<T> {}

pub unsafe fn __static_init_DrawShapeLastShape_80() -> DrawShapeLastShape_80_SyncCell<*const c_void> {
    DrawShapeLastShape_80_SyncCell(unsafe {  std::ptr::null()
    })
}

/// The static, initialised exactly once.
pub static DrawShapeLastShape_80: std::sync::OnceLock<DrawShapeLastShape_80_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastShape_80_get() -> &'static *const c_void {
    &DrawShapeLastShape_80.get_or_init(|| unsafe { __static_init_DrawShapeLastShape_80() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastShape_80_get_mut() -> &'static mut *const c_void {
    let cell = DrawShapeLastShape_80.get_or_init(|| unsafe { __static_init_DrawShapeLastShape_80() });
    &mut (*(cell as *const DrawShapeLastShape_80_SyncCell<*const c_void> as *mut DrawShapeLastShape_80_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawShapeLastFading_81_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawShapeLastFading_81_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawShapeLastFading_81_SyncCell<T> {}
unsafe impl<T> Send for DrawShapeLastFading_81_SyncCell<T> {}

pub unsafe fn __static_init_DrawShapeLastFading_81() -> DrawShapeLastFading_81_SyncCell<*const c_void> {
    DrawShapeLastFading_81_SyncCell(unsafe {  std::ptr::null()
    })
}

/// The static, initialised exactly once.
pub static DrawShapeLastFading_81: std::sync::OnceLock<DrawShapeLastFading_81_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastFading_81_get() -> &'static *const c_void {
    &DrawShapeLastFading_81.get_or_init(|| unsafe { __static_init_DrawShapeLastFading_81() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastFading_81_get_mut() -> &'static mut *const c_void {
    let cell = DrawShapeLastFading_81.get_or_init(|| unsafe { __static_init_DrawShapeLastFading_81() });
    &mut (*(cell as *const DrawShapeLastFading_81_SyncCell<*const c_void> as *mut DrawShapeLastFading_81_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawShapeLastGhost_82_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawShapeLastGhost_82_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawShapeLastGhost_82_SyncCell<T> {}
unsafe impl<T> Send for DrawShapeLastGhost_82_SyncCell<T> {}

pub unsafe fn __static_init_DrawShapeLastGhost_82() -> DrawShapeLastGhost_82_SyncCell<*const c_void> {
    DrawShapeLastGhost_82_SyncCell(unsafe {  std::ptr::null()
    })
}

/// The static, initialised exactly once.
pub static DrawShapeLastGhost_82: std::sync::OnceLock<DrawShapeLastGhost_82_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastGhost_82_get() -> &'static *const c_void {
    &DrawShapeLastGhost_82.get_or_init(|| unsafe { __static_init_DrawShapeLastGhost_82() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastGhost_82_get_mut() -> &'static mut *const c_void {
    let cell = DrawShapeLastGhost_82.get_or_init(|| unsafe { __static_init_DrawShapeLastGhost_82() });
    &mut (*(cell as *const DrawShapeLastGhost_82_SyncCell<*const c_void> as *mut DrawShapeLastGhost_82_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawShapeLastObj_83_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawShapeLastObj_83_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawShapeLastObj_83_SyncCell<T> {}
unsafe impl<T> Send for DrawShapeLastObj_83_SyncCell<T> {}

pub unsafe fn __static_init_DrawShapeLastObj_83() -> DrawShapeLastObj_83_SyncCell<*const ObjectClass> {
    DrawShapeLastObj_83_SyncCell(unsafe {  std::ptr::null()
    })
}

/// The static, initialised exactly once.
pub static DrawShapeLastObj_83: std::sync::OnceLock<DrawShapeLastObj_83_SyncCell<*const ObjectClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastObj_83_get() -> &'static *const ObjectClass {
    &DrawShapeLastObj_83.get_or_init(|| unsafe { __static_init_DrawShapeLastObj_83() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawShapeLastObj_83_get_mut() -> &'static mut *const ObjectClass {
    let cell = DrawShapeLastObj_83.get_or_init(|| unsafe { __static_init_DrawShapeLastObj_83() });
    &mut (*(cell as *const DrawShapeLastObj_83_SyncCell<*const ObjectClass> as *mut DrawShapeLastObj_83_SyncCell<*const ObjectClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ExplosionCalls_84_SyncCell<T>(T);
impl<T> std::ops::Deref for ExplosionCalls_84_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ExplosionCalls_84_SyncCell<T> {}
unsafe impl<T> Send for ExplosionCalls_84_SyncCell<T> {}

pub unsafe fn __static_init_ExplosionCalls_84() -> ExplosionCalls_84_SyncCell<i32> {
    ExplosionCalls_84_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ExplosionCalls_84: std::sync::OnceLock<ExplosionCalls_84_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ExplosionCalls_84_get() -> &'static i32 {
    &ExplosionCalls_84.get_or_init(|| unsafe { __static_init_ExplosionCalls_84() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ExplosionCalls_84_get_mut() -> &'static mut i32 {
    let cell = ExplosionCalls_84.get_or_init(|| unsafe { __static_init_ExplosionCalls_84() });
    &mut (*(cell as *const ExplosionCalls_84_SyncCell<i32> as *mut ExplosionCalls_84_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ExplosionLastCoord_85_SyncCell<T>(T);
impl<T> std::ops::Deref for ExplosionLastCoord_85_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ExplosionLastCoord_85_SyncCell<T> {}
unsafe impl<T> Send for ExplosionLastCoord_85_SyncCell<T> {}

pub unsafe fn __static_init_ExplosionLastCoord_85() -> ExplosionLastCoord_85_SyncCell<u32> {
    ExplosionLastCoord_85_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static ExplosionLastCoord_85: std::sync::OnceLock<ExplosionLastCoord_85_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ExplosionLastCoord_85_get() -> &'static u32 {
    &ExplosionLastCoord_85.get_or_init(|| unsafe { __static_init_ExplosionLastCoord_85() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ExplosionLastCoord_85_get_mut() -> &'static mut u32 {
    let cell = ExplosionLastCoord_85.get_or_init(|| unsafe { __static_init_ExplosionLastCoord_85() });
    &mut (*(cell as *const ExplosionLastCoord_85_SyncCell<u32> as *mut ExplosionLastCoord_85_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ExplosionLastStrength_86_SyncCell<T>(T);
impl<T> std::ops::Deref for ExplosionLastStrength_86_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ExplosionLastStrength_86_SyncCell<T> {}
unsafe impl<T> Send for ExplosionLastStrength_86_SyncCell<T> {}

pub unsafe fn __static_init_ExplosionLastStrength_86() -> ExplosionLastStrength_86_SyncCell<i32> {
    ExplosionLastStrength_86_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ExplosionLastStrength_86: std::sync::OnceLock<ExplosionLastStrength_86_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ExplosionLastStrength_86_get() -> &'static i32 {
    &ExplosionLastStrength_86.get_or_init(|| unsafe { __static_init_ExplosionLastStrength_86() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ExplosionLastStrength_86_get_mut() -> &'static mut i32 {
    let cell = ExplosionLastStrength_86.get_or_init(|| unsafe { __static_init_ExplosionLastStrength_86() });
    &mut (*(cell as *const ExplosionLastStrength_86_SyncCell<i32> as *mut ExplosionLastStrength_86_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ExplosionLastWarhead_87_SyncCell<T>(T);
impl<T> std::ops::Deref for ExplosionLastWarhead_87_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ExplosionLastWarhead_87_SyncCell<T> {}
unsafe impl<T> Send for ExplosionLastWarhead_87_SyncCell<T> {}

pub unsafe fn __static_init_ExplosionLastWarhead_87() -> ExplosionLastWarhead_87_SyncCell<WarheadType> {
    ExplosionLastWarhead_87_SyncCell(unsafe {  WarheadType_WARHEAD_NONE
    })
}

/// The static, initialised exactly once.
pub static ExplosionLastWarhead_87: std::sync::OnceLock<ExplosionLastWarhead_87_SyncCell<WarheadType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ExplosionLastWarhead_87_get() -> &'static WarheadType {
    &ExplosionLastWarhead_87.get_or_init(|| unsafe { __static_init_ExplosionLastWarhead_87() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ExplosionLastWarhead_87_get_mut() -> &'static mut WarheadType {
    let cell = ExplosionLastWarhead_87.get_or_init(|| unsafe { __static_init_ExplosionLastWarhead_87() });
    &mut (*(cell as *const ExplosionLastWarhead_87_SyncCell<WarheadType> as *mut ExplosionLastWarhead_87_SyncCell<WarheadType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ExplosionLastSource_88_SyncCell<T>(T);
impl<T> std::ops::Deref for ExplosionLastSource_88_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ExplosionLastSource_88_SyncCell<T> {}
unsafe impl<T> Send for ExplosionLastSource_88_SyncCell<T> {}

pub unsafe fn __static_init_ExplosionLastSource_88() -> ExplosionLastSource_88_SyncCell<*mut TechnoClass> {
    ExplosionLastSource_88_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static ExplosionLastSource_88: std::sync::OnceLock<ExplosionLastSource_88_SyncCell<*mut TechnoClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ExplosionLastSource_88_get() -> &'static *mut TechnoClass {
    &ExplosionLastSource_88.get_or_init(|| unsafe { __static_init_ExplosionLastSource_88() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ExplosionLastSource_88_get_mut() -> &'static mut *mut TechnoClass {
    let cell = ExplosionLastSource_88.get_or_init(|| unsafe { __static_init_ExplosionLastSource_88() });
    &mut (*(cell as *const ExplosionLastSource_88_SyncCell<*mut TechnoClass> as *mut ExplosionLastSource_88_SyncCell<*mut TechnoClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShortenCalls_127_SyncCell<T>(T);
impl<T> std::ops::Deref for ShortenCalls_127_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShortenCalls_127_SyncCell<T> {}
unsafe impl<T> Send for ShortenCalls_127_SyncCell<T> {}

pub unsafe fn __static_init_ShortenCalls_127() -> ShortenCalls_127_SyncCell<i32> {
    ShortenCalls_127_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ShortenCalls_127: std::sync::OnceLock<ShortenCalls_127_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShortenCalls_127_get() -> &'static i32 {
    &ShortenCalls_127.get_or_init(|| unsafe { __static_init_ShortenCalls_127() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShortenCalls_127_get_mut() -> &'static mut i32 {
    let cell = ShortenCalls_127.get_or_init(|| unsafe { __static_init_ShortenCalls_127() });
    &mut (*(cell as *const ShortenCalls_127_SyncCell<i32> as *mut ShortenCalls_127_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ExplosionVictim_128_SyncCell<T>(T);
impl<T> std::ops::Deref for ExplosionVictim_128_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ExplosionVictim_128_SyncCell<T> {}
unsafe impl<T> Send for ExplosionVictim_128_SyncCell<T> {}

pub unsafe fn __static_init_ExplosionVictim_128() -> ExplosionVictim_128_SyncCell<*mut c_void> {
    ExplosionVictim_128_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static ExplosionVictim_128: std::sync::OnceLock<ExplosionVictim_128_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ExplosionVictim_128_get() -> &'static *mut c_void {
    &ExplosionVictim_128.get_or_init(|| unsafe { __static_init_ExplosionVictim_128() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ExplosionVictim_128_get_mut() -> &'static mut *mut c_void {
    let cell = ExplosionVictim_128.get_or_init(|| unsafe { __static_init_ExplosionVictim_128() });
    &mut (*(cell as *const ExplosionVictim_128_SyncCell<*mut c_void> as *mut ExplosionVictim_128_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ANIM_POOL_SLOTS_129_SyncCell<T>(T);
impl<T> std::ops::Deref for ANIM_POOL_SLOTS_129_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ANIM_POOL_SLOTS_129_SyncCell<T> {}
unsafe impl<T> Send for ANIM_POOL_SLOTS_129_SyncCell<T> {}

pub unsafe fn __static_init_ANIM_POOL_SLOTS_129() -> ANIM_POOL_SLOTS_129_SyncCell<i32> {
    ANIM_POOL_SLOTS_129_SyncCell(unsafe {  32
    })
}

/// The static, initialised exactly once.
pub static ANIM_POOL_SLOTS_129: std::sync::OnceLock<ANIM_POOL_SLOTS_129_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ANIM_POOL_SLOTS_129_get() -> &'static i32 {
    &ANIM_POOL_SLOTS_129.get_or_init(|| unsafe { __static_init_ANIM_POOL_SLOTS_129() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ANIM_POOL_SLOTS_129_get_mut() -> &'static mut i32 {
    let cell = ANIM_POOL_SLOTS_129.get_or_init(|| unsafe { __static_init_ANIM_POOL_SLOTS_129() });
    &mut (*(cell as *const ANIM_POOL_SLOTS_129_SyncCell<i32> as *mut ANIM_POOL_SLOTS_129_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AnimStorage_130_SyncCell<T>(T);
impl<T> std::ops::Deref for AnimStorage_130_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AnimStorage_130_SyncCell<T> {}
unsafe impl<T> Send for AnimStorage_130_SyncCell<T> {}

pub unsafe fn __static_init_AnimStorage_130() -> AnimStorage_130_SyncCell<[[u64; 128]; 32]> {
    AnimStorage_130_SyncCell(unsafe {  [[0_u64; 128]; 32]
    })
}

/// The static, initialised exactly once.
pub static AnimStorage_130: std::sync::OnceLock<AnimStorage_130_SyncCell<[[u64; 128]; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AnimStorage_130_get() -> &'static [[u64; 128]; 32] {
    &AnimStorage_130.get_or_init(|| unsafe { __static_init_AnimStorage_130() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AnimStorage_130_get_mut() -> &'static mut [[u64; 128]; 32] {
    let cell = AnimStorage_130.get_or_init(|| unsafe { __static_init_AnimStorage_130() });
    &mut (*(cell as *const AnimStorage_130_SyncCell<[[u64; 128]; 32]> as *mut AnimStorage_130_SyncCell<[[u64; 128]; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AnimSlotUsed_131_SyncCell<T>(T);
impl<T> std::ops::Deref for AnimSlotUsed_131_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AnimSlotUsed_131_SyncCell<T> {}
unsafe impl<T> Send for AnimSlotUsed_131_SyncCell<T> {}

pub unsafe fn __static_init_AnimSlotUsed_131() -> AnimSlotUsed_131_SyncCell<[bool; 32]> {
    AnimSlotUsed_131_SyncCell(unsafe {  [false; 32]
    })
}

/// The static, initialised exactly once.
pub static AnimSlotUsed_131: std::sync::OnceLock<AnimSlotUsed_131_SyncCell<[bool; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AnimSlotUsed_131_get() -> &'static [bool; 32] {
    &AnimSlotUsed_131.get_or_init(|| unsafe { __static_init_AnimSlotUsed_131() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AnimSlotUsed_131_get_mut() -> &'static mut [bool; 32] {
    let cell = AnimSlotUsed_131.get_or_init(|| unsafe { __static_init_AnimSlotUsed_131() });
    &mut (*(cell as *const AnimSlotUsed_131_SyncCell<[bool; 32]> as *mut AnimSlotUsed_131_SyncCell<[bool; 32]>)).0
}
pub unsafe fn Anim_Slot_Index_132(mut ptr: *const AnimClass) -> i32 {
    if (ptr).is_null() {
        return (-1_i32);
    }
    let mut raw_: *const u8 = (ptr as *const u8);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*ANIM_POOL_SLOTS_129_get_mut()))
        {
            'for_body: {
                if ((raw_)
                    == (((*AnimStorage_130_get_mut())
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
struct AnimTypeSlots_133_SyncCell<T>(T);
impl<T> std::ops::Deref for AnimTypeSlots_133_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AnimTypeSlots_133_SyncCell<T> {}
unsafe impl<T> Send for AnimTypeSlots_133_SyncCell<T> {}

pub unsafe fn __static_init_AnimTypeSlots_133() -> AnimTypeSlots_133_SyncCell<[AnimTypeClass; 86]> {
    AnimTypeSlots_133_SyncCell(unsafe {
        std::array::from_fn::<_, 86, _>(|_| {
            let mut __v: AnimTypeClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static AnimTypeSlots_133: std::sync::OnceLock<AnimTypeSlots_133_SyncCell<[AnimTypeClass; 86]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AnimTypeSlots_133_get() -> &'static [AnimTypeClass; 86] {
    &AnimTypeSlots_133.get_or_init(|| unsafe { __static_init_AnimTypeSlots_133() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AnimTypeSlots_133_get_mut() -> &'static mut [AnimTypeClass; 86] {
    let cell = AnimTypeSlots_133.get_or_init(|| unsafe { __static_init_AnimTypeSlots_133() });
    &mut (*(cell as *const AnimTypeSlots_133_SyncCell<[AnimTypeClass; 86]> as *mut AnimTypeSlots_133_SyncCell<[AnimTypeClass; 86]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FixtureRegistry_134_SyncCell<T>(T);
impl<T> std::ops::Deref for FixtureRegistry_134_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FixtureRegistry_134_SyncCell<T> {}
unsafe impl<T> Send for FixtureRegistry_134_SyncCell<T> {}

pub unsafe fn __static_init_FixtureRegistry_134() -> FixtureRegistry_134_SyncCell<[*mut ObjectClass; 128]> {
    FixtureRegistry_134_SyncCell(unsafe {  [std::ptr::null_mut(); 128]
    })
}

/// The static, initialised exactly once.
pub static FixtureRegistry_134: std::sync::OnceLock<FixtureRegistry_134_SyncCell<[*mut ObjectClass; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FixtureRegistry_134_get() -> &'static [*mut ObjectClass; 128] {
    &FixtureRegistry_134.get_or_init(|| unsafe { __static_init_FixtureRegistry_134() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FixtureRegistry_134_get_mut() -> &'static mut [*mut ObjectClass; 128] {
    let cell = FixtureRegistry_134.get_or_init(|| unsafe { __static_init_FixtureRegistry_134() });
    &mut (*(cell as *const FixtureRegistry_134_SyncCell<[*mut ObjectClass; 128]> as *mut FixtureRegistry_134_SyncCell<[*mut ObjectClass; 128]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FixtureRegistryCount_135_SyncCell<T>(T);
impl<T> std::ops::Deref for FixtureRegistryCount_135_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FixtureRegistryCount_135_SyncCell<T> {}
unsafe impl<T> Send for FixtureRegistryCount_135_SyncCell<T> {}

pub unsafe fn __static_init_FixtureRegistryCount_135() -> FixtureRegistryCount_135_SyncCell<i32> {
    FixtureRegistryCount_135_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static FixtureRegistryCount_135: std::sync::OnceLock<FixtureRegistryCount_135_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FixtureRegistryCount_135_get() -> &'static i32 {
    &FixtureRegistryCount_135.get_or_init(|| unsafe { __static_init_FixtureRegistryCount_135() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FixtureRegistryCount_135_get_mut() -> &'static mut i32 {
    let cell = FixtureRegistryCount_135.get_or_init(|| unsafe { __static_init_FixtureRegistryCount_135() });
    &mut (*(cell as *const FixtureRegistryCount_135_SyncCell<i32> as *mut FixtureRegistryCount_135_SyncCell<i32>)).0
}
impl AnimPoolClass {
pub unsafe fn ID(this: *const Self, mut ptr: *const AnimClass) -> i32 {
        let mut slot: i32 = (unsafe { Anim_Slot_Index_132(ptr) });
        return (if ((slot) < (0)) { 0 } else { ((slot) + (1)) });
    }
pub unsafe fn Allocate(this: *mut Self) -> *mut c_void {
        (*this).AllocateCalls.postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*ANIM_POOL_SLOTS_129_get_mut()))
            {
                'for_body: {
                    if !((*AnimSlotUsed_131_get_mut())
                        [(i) as usize])
                    {
                        (*AnimSlotUsed_131_get_mut())
                            [(i) as usize] = true;
                        return ((*AnimStorage_130_get_mut())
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
                < (*ANIM_POOL_SLOTS_129_get_mut()))
            {
                'for_body: {
                    if (*AnimSlotUsed_131_get_mut())
                        [(i) as usize]
                    {
                        (*AnimSlotUsed_131_get_mut())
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
        let mut slot: i32 = (unsafe { Anim_Slot_Index_132((ptr).cast_const()) });
        if ((slot) >= (0)) {
            (*AnimSlotUsed_131_get_mut())[(slot) as usize] =
                false;
        }
    }
pub unsafe fn Count(this: *const Self) -> i32 {
        let mut n: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*ANIM_POOL_SLOTS_129_get_mut()))
            {
                'for_body: {
                    if (*AnimSlotUsed_131_get_mut())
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
                < (*ANIM_POOL_SLOTS_129_get_mut()))
            {
                'for_body: {
                    if (*AnimSlotUsed_131_get_mut())
                        [(i) as usize]
                    {
                        if ((seen) == (index)) {
                            return ((*AnimStorage_130_get_mut())[(i) as usize]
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
struct Anims_92_SyncCell<T>(T);
impl<T> std::ops::Deref for Anims_92_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Anims_92_SyncCell<T> {}
unsafe impl<T> Send for Anims_92_SyncCell<T> {}

pub unsafe fn __static_init_Anims_92() -> Anims_92_SyncCell<AnimPoolClass> {
    Anims_92_SyncCell(unsafe {
    {
        let mut __v: AnimPoolClass = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Anims_92: std::sync::OnceLock<Anims_92_SyncCell<AnimPoolClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Anims_92_get() -> &'static AnimPoolClass {
    &Anims_92.get_or_init(|| unsafe { __static_init_Anims_92() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Anims_92_get_mut() -> &'static mut AnimPoolClass {
    let cell = Anims_92.get_or_init(|| unsafe { __static_init_Anims_92() });
    &mut (*(cell as *const Anims_92_SyncCell<AnimPoolClass> as *mut Anims_92_SyncCell<AnimPoolClass>)).0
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
        return &mut ((*AnimTypeSlots_133_get_mut())
            [(idx) as usize]);
    }
}
pub unsafe fn AnimStub_TypeSlot_136(mut type_: i32) -> *mut AnimTypeClass {
    let mut idx: i32 = ((type_) + (1));
    if ((idx) < (0)) || ((idx) >= (86)) {
        return std::ptr::null_mut();
    }
    return (&mut (*AnimTypeSlots_133_get_mut())[(idx) as usize]
        as *mut AnimTypeClass);
}
pub unsafe fn Stub_RegisterObject_137(mut obj: *mut ObjectClass) {
    if (obj).is_null() {
        return;
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i)
            < (*FixtureRegistryCount_135_get_mut()))
        {
            'for_body: {
                if (((*FixtureRegistry_134_get_mut())
                    [(i) as usize])
                    == (obj))
                {
                    return;
                }
            }
            i.postfix_inc();
        }
    }
    if ((*FixtureRegistryCount_135_get_mut()) < (128)) {
        (*FixtureRegistry_134_get_mut())
            [((*FixtureRegistryCount_135_get_mut())
                .postfix_inc()) as usize] = obj;
    }
}
pub unsafe fn Stub_UnregisterObject_138(mut obj: *mut ObjectClass) {
    {
        let mut i: i32 = 0;
        'loop_: while ((i)
            < (*FixtureRegistryCount_135_get_mut()))
        {
            'for_body: {
                if (((*FixtureRegistry_134_get_mut())
                    [(i) as usize])
                    == (obj))
                {
                    {
                        let mut j: i32 = ((i) + (1));
                        'loop__4: while ((j)
                            < (*FixtureRegistryCount_135_get_mut()))
                        {
                            'for_body_4: {
                                (*FixtureRegistry_134_get_mut())[((j) - (1)) as usize] = (*FixtureRegistry_134_get_mut())[(j) as usize];
                            }
                            j.postfix_inc();
                        }
                    }
                    (*FixtureRegistryCount_135_get_mut())
                        .postfix_dec();
                    return;
                }
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn Stub_ResetRegistry_139() {
    (*FixtureRegistryCount_135_get_mut()) = 0;
}
pub unsafe fn Registry_Find_140(mut target: u16) -> *mut ObjectClass {
    let mut kind: i32 = (unsafe { Target_Kind_9(target) });
    let mut val: i32 = (unsafe { Target_Value_10(target) });
    {
        let mut i: i32 = 0;
        'loop_: while ((i)
            < (*FixtureRegistryCount_135_get_mut()))
        {
            'for_body: {
                let mut obj: *mut ObjectClass =
                    (*FixtureRegistry_134_get_mut())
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
            && ((val) <= (*ANIM_POOL_SLOTS_129_get_mut()))
        {
            return ((*AnimStorage_130_get_mut())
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
    mut shapefile: *const c_void,
    mut shapenum: i32,
    mut x: i32,
    mut y: i32,
    mut window: WindowNumberType,
    mut flags: i32,
    mut fadingdata: *const c_void,
    mut ghostdata: *const c_void,
    mut virtualscale: i32,
    mut width: i32,
    mut height: i32,
) {
    (*DrawShapeCalls_74_get_mut()).postfix_inc();
    (*DrawShapeLastObj_83_get_mut()) = object;
    (*DrawShapeLastShape_80_get_mut()) = shapefile;
    (*DrawShapeLastNum_77_get_mut()) = shapenum;
    (*DrawShapeLastX_75_get_mut()) = x;
    (*DrawShapeLastY_76_get_mut()) = y;
    (*DrawShapeLastWindow_78_get_mut()) = (window as i32);
    (*DrawShapeLastFlags_79_get_mut()) = flags;
    (*DrawShapeLastFading_81_get_mut()) = fadingdata;
    (*DrawShapeLastGhost_82_get_mut()) = ghostdata;
}
pub unsafe fn Explosion_Damage_123(
    mut coord: u32,
    mut strength: i32,
    mut source: *mut TechnoClass,
    mut warhead: WarheadType,
) {
    (*ExplosionCalls_84_get_mut()).postfix_inc();
    (*ExplosionLastCoord_85_get_mut()) = coord;
    (*ExplosionLastStrength_86_get_mut()) = strength;
    (*ExplosionLastSource_88_get_mut()) = source;
    (*ExplosionLastWarhead_87_get_mut()) = warhead;
    if !((*ExplosionVictim_128_get_mut()).is_null()) {
        (*((*ExplosionVictim_128_get_mut())
            as *mut ObjectClass))
            .IsActive = (false as u32);
    }
}
pub unsafe fn BulletStub_SetExplosionVictim_143(mut victim: *mut c_void) {
    (*ExplosionVictim_128_get_mut()) = victim;
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameSpeed_98_SyncCell<T>(T);
impl<T> std::ops::Deref for GameSpeed_98_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameSpeed_98_SyncCell<T> {}
unsafe impl<T> Send for GameSpeed_98_SyncCell<T> {}

pub unsafe fn __static_init_GameSpeed_98() -> GameSpeed_98_SyncCell<i32> {
    GameSpeed_98_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static GameSpeed_98: std::sync::OnceLock<GameSpeed_98_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameSpeed_98_get() -> &'static i32 {
    &GameSpeed_98.get_or_init(|| unsafe { __static_init_GameSpeed_98() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameSpeed_98_get_mut() -> &'static mut i32 {
    let cell = GameSpeed_98.get_or_init(|| unsafe { __static_init_GameSpeed_98() });
    &mut (*(cell as *const GameSpeed_98_SyncCell<i32> as *mut GameSpeed_98_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Options_100_SyncCell<T>(T);
impl<T> std::ops::Deref for Options_100_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Options_100_SyncCell<T> {}
unsafe impl<T> Send for Options_100_SyncCell<T> {}

pub unsafe fn __static_init_Options_100() -> Options_100_SyncCell<OptionsClass> {
    Options_100_SyncCell(unsafe {
        {
            let mut __v: OptionsClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static Options_100: std::sync::OnceLock<Options_100_SyncCell<OptionsClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Options_100_get() -> &'static OptionsClass {
    &Options_100.get_or_init(|| unsafe { __static_init_Options_100() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Options_100_get_mut() -> &'static mut OptionsClass {
    let cell = Options_100.get_or_init(|| unsafe { __static_init_Options_100() });
    &mut (*(cell as *const Options_100_SyncCell<OptionsClass> as *mut Options_100_SyncCell<OptionsClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Houses_144_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Houses_144_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Houses_144_SyncCell<T> {}
unsafe impl<T> Send for CNC_Houses_144_SyncCell<T> {}

pub unsafe fn __static_init_CNC_Houses_144() -> CNC_Houses_144_SyncCell<[HouseClass; 10]> {
    CNC_Houses_144_SyncCell(unsafe {
        std::array::from_fn::<_, 10, _>(|_| {
            let mut __v: HouseClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static CNC_Houses_144: std::sync::OnceLock<CNC_Houses_144_SyncCell<[HouseClass; 10]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Houses_144_get() -> &'static [HouseClass; 10] {
    &CNC_Houses_144.get_or_init(|| unsafe { __static_init_CNC_Houses_144() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Houses_144_get_mut() -> &'static mut [HouseClass; 10] {
    let cell = CNC_Houses_144.get_or_init(|| unsafe { __static_init_CNC_Houses_144() });
    &mut (*(cell as *const CNC_Houses_144_SyncCell<[HouseClass; 10]> as *mut CNC_Houses_144_SyncCell<[HouseClass; 10]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SoundEffectCalls_145_SyncCell<T>(T);
impl<T> std::ops::Deref for SoundEffectCalls_145_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SoundEffectCalls_145_SyncCell<T> {}
unsafe impl<T> Send for SoundEffectCalls_145_SyncCell<T> {}

pub unsafe fn __static_init_SoundEffectCalls_145() -> SoundEffectCalls_145_SyncCell<i32> {
    SoundEffectCalls_145_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SoundEffectCalls_145: std::sync::OnceLock<SoundEffectCalls_145_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SoundEffectCalls_145_get() -> &'static i32 {
    &SoundEffectCalls_145.get_or_init(|| unsafe { __static_init_SoundEffectCalls_145() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SoundEffectCalls_145_get_mut() -> &'static mut i32 {
    let cell = SoundEffectCalls_145.get_or_init(|| unsafe { __static_init_SoundEffectCalls_145() });
    &mut (*(cell as *const SoundEffectCalls_145_SyncCell<i32> as *mut SoundEffectCalls_145_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SoundLastSound_146_SyncCell<T>(T);
impl<T> std::ops::Deref for SoundLastSound_146_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SoundLastSound_146_SyncCell<T> {}
unsafe impl<T> Send for SoundLastSound_146_SyncCell<T> {}

pub unsafe fn __static_init_SoundLastSound_146() -> SoundLastSound_146_SyncCell<VocType> {
    SoundLastSound_146_SyncCell(unsafe {  VocType_VOC_NONE
    })
}

/// The static, initialised exactly once.
pub static SoundLastSound_146: std::sync::OnceLock<SoundLastSound_146_SyncCell<VocType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SoundLastSound_146_get() -> &'static VocType {
    &SoundLastSound_146.get_or_init(|| unsafe { __static_init_SoundLastSound_146() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SoundLastSound_146_get_mut() -> &'static mut VocType {
    let cell = SoundLastSound_146.get_or_init(|| unsafe { __static_init_SoundLastSound_146() });
    &mut (*(cell as *const SoundLastSound_146_SyncCell<VocType> as *mut SoundLastSound_146_SyncCell<VocType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SoundLastCoord_147_SyncCell<T>(T);
impl<T> std::ops::Deref for SoundLastCoord_147_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SoundLastCoord_147_SyncCell<T> {}
unsafe impl<T> Send for SoundLastCoord_147_SyncCell<T> {}

pub unsafe fn __static_init_SoundLastCoord_147() -> SoundLastCoord_147_SyncCell<u32> {
    SoundLastCoord_147_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static SoundLastCoord_147: std::sync::OnceLock<SoundLastCoord_147_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SoundLastCoord_147_get() -> &'static u32 {
    &SoundLastCoord_147.get_or_init(|| unsafe { __static_init_SoundLastCoord_147() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SoundLastCoord_147_get_mut() -> &'static mut u32 {
    let cell = SoundLastCoord_147.get_or_init(|| unsafe { __static_init_SoundLastCoord_147() });
    &mut (*(cell as *const SoundLastCoord_147_SyncCell<u32> as *mut SoundLastCoord_147_SyncCell<u32>)).0
}
pub unsafe fn Sound_Effect_121(mut sound: VocType, mut coord: u32) {
    (*SoundEffectCalls_145_get_mut()).postfix_inc();
    (*SoundLastSound_146_get_mut()) = sound;
    (*SoundLastCoord_147_get_mut()) = coord;
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BuildFrameCountCalls_148_SyncCell<T>(T);
impl<T> std::ops::Deref for BuildFrameCountCalls_148_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BuildFrameCountCalls_148_SyncCell<T> {}
unsafe impl<T> Send for BuildFrameCountCalls_148_SyncCell<T> {}

pub unsafe fn __static_init_BuildFrameCountCalls_148() -> BuildFrameCountCalls_148_SyncCell<i32> {
    BuildFrameCountCalls_148_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static BuildFrameCountCalls_148: std::sync::OnceLock<BuildFrameCountCalls_148_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BuildFrameCountCalls_148_get() -> &'static i32 {
    &BuildFrameCountCalls_148.get_or_init(|| unsafe { __static_init_BuildFrameCountCalls_148() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BuildFrameCountCalls_148_get_mut() -> &'static mut i32 {
    let cell = BuildFrameCountCalls_148.get_or_init(|| unsafe { __static_init_BuildFrameCountCalls_148() });
    &mut (*(cell as *const BuildFrameCountCalls_148_SyncCell<i32> as *mut BuildFrameCountCalls_148_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BuildFrameCountFixture_149_SyncCell<T>(T);
impl<T> std::ops::Deref for BuildFrameCountFixture_149_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BuildFrameCountFixture_149_SyncCell<T> {}
unsafe impl<T> Send for BuildFrameCountFixture_149_SyncCell<T> {}

pub unsafe fn __static_init_BuildFrameCountFixture_149() -> BuildFrameCountFixture_149_SyncCell<i32> {
    BuildFrameCountFixture_149_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static BuildFrameCountFixture_149: std::sync::OnceLock<BuildFrameCountFixture_149_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BuildFrameCountFixture_149_get() -> &'static i32 {
    &BuildFrameCountFixture_149.get_or_init(|| unsafe { __static_init_BuildFrameCountFixture_149() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BuildFrameCountFixture_149_get_mut() -> &'static mut i32 {
    let cell = BuildFrameCountFixture_149.get_or_init(|| unsafe { __static_init_BuildFrameCountFixture_149() });
    &mut (*(cell as *const BuildFrameCountFixture_149_SyncCell<i32> as *mut BuildFrameCountFixture_149_SyncCell<i32>)).0
}
pub unsafe fn Get_Build_Frame_Count_102(mut shape: *const c_void) -> i32 {
    (*BuildFrameCountCalls_148_get_mut()).postfix_inc();
    return (*BuildFrameCountFixture_149_get_mut());
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BuildFrameHeightCalls_150_SyncCell<T>(T);
impl<T> std::ops::Deref for BuildFrameHeightCalls_150_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BuildFrameHeightCalls_150_SyncCell<T> {}
unsafe impl<T> Send for BuildFrameHeightCalls_150_SyncCell<T> {}

pub unsafe fn __static_init_BuildFrameHeightCalls_150() -> BuildFrameHeightCalls_150_SyncCell<i32> {
    BuildFrameHeightCalls_150_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static BuildFrameHeightCalls_150: std::sync::OnceLock<BuildFrameHeightCalls_150_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BuildFrameHeightCalls_150_get() -> &'static i32 {
    &BuildFrameHeightCalls_150.get_or_init(|| unsafe { __static_init_BuildFrameHeightCalls_150() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BuildFrameHeightCalls_150_get_mut() -> &'static mut i32 {
    let cell = BuildFrameHeightCalls_150.get_or_init(|| unsafe { __static_init_BuildFrameHeightCalls_150() });
    &mut (*(cell as *const BuildFrameHeightCalls_150_SyncCell<i32> as *mut BuildFrameHeightCalls_150_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BuildFrameHeightFixture_151_SyncCell<T>(T);
impl<T> std::ops::Deref for BuildFrameHeightFixture_151_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BuildFrameHeightFixture_151_SyncCell<T> {}
unsafe impl<T> Send for BuildFrameHeightFixture_151_SyncCell<T> {}

pub unsafe fn __static_init_BuildFrameHeightFixture_151() -> BuildFrameHeightFixture_151_SyncCell<i32> {
    BuildFrameHeightFixture_151_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static BuildFrameHeightFixture_151: std::sync::OnceLock<BuildFrameHeightFixture_151_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BuildFrameHeightFixture_151_get() -> &'static i32 {
    &BuildFrameHeightFixture_151.get_or_init(|| unsafe { __static_init_BuildFrameHeightFixture_151() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BuildFrameHeightFixture_151_get_mut() -> &'static mut i32 {
    let cell = BuildFrameHeightFixture_151.get_or_init(|| unsafe { __static_init_BuildFrameHeightFixture_151() });
    &mut (*(cell as *const BuildFrameHeightFixture_151_SyncCell<i32> as *mut BuildFrameHeightFixture_151_SyncCell<i32>)).0
}
pub unsafe fn Get_Build_Frame_Height_117(mut shape: *const c_void) -> i32 {
    (*BuildFrameHeightCalls_150_get_mut()).postfix_inc();
    return (*BuildFrameHeightFixture_151_get_mut());
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FileTimeCalls_152_SyncCell<T>(T);
impl<T> std::ops::Deref for FileTimeCalls_152_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FileTimeCalls_152_SyncCell<T> {}
unsafe impl<T> Send for FileTimeCalls_152_SyncCell<T> {}

pub unsafe fn __static_init_FileTimeCalls_152() -> FileTimeCalls_152_SyncCell<i32> {
    FileTimeCalls_152_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static FileTimeCalls_152: std::sync::OnceLock<FileTimeCalls_152_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FileTimeCalls_152_get() -> &'static i32 {
    &FileTimeCalls_152.get_or_init(|| unsafe { __static_init_FileTimeCalls_152() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FileTimeCalls_152_get_mut() -> &'static mut i32 {
    let cell = FileTimeCalls_152.get_or_init(|| unsafe { __static_init_FileTimeCalls_152() });
    &mut (*(cell as *const FileTimeCalls_152_SyncCell<i32> as *mut FileTimeCalls_152_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FileTimeLowFixture_153_SyncCell<T>(T);
impl<T> std::ops::Deref for FileTimeLowFixture_153_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FileTimeLowFixture_153_SyncCell<T> {}
unsafe impl<T> Send for FileTimeLowFixture_153_SyncCell<T> {}

pub unsafe fn __static_init_FileTimeLowFixture_153() -> FileTimeLowFixture_153_SyncCell<u32> {
    FileTimeLowFixture_153_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static FileTimeLowFixture_153: std::sync::OnceLock<FileTimeLowFixture_153_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FileTimeLowFixture_153_get() -> &'static u32 {
    &FileTimeLowFixture_153.get_or_init(|| unsafe { __static_init_FileTimeLowFixture_153() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FileTimeLowFixture_153_get_mut() -> &'static mut u32 {
    let cell = FileTimeLowFixture_153.get_or_init(|| unsafe { __static_init_FileTimeLowFixture_153() });
    &mut (*(cell as *const FileTimeLowFixture_153_SyncCell<u32> as *mut FileTimeLowFixture_153_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FileTimeHighFixture_154_SyncCell<T>(T);
impl<T> std::ops::Deref for FileTimeHighFixture_154_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FileTimeHighFixture_154_SyncCell<T> {}
unsafe impl<T> Send for FileTimeHighFixture_154_SyncCell<T> {}

pub unsafe fn __static_init_FileTimeHighFixture_154() -> FileTimeHighFixture_154_SyncCell<u32> {
    FileTimeHighFixture_154_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static FileTimeHighFixture_154: std::sync::OnceLock<FileTimeHighFixture_154_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FileTimeHighFixture_154_get() -> &'static u32 {
    &FileTimeHighFixture_154.get_or_init(|| unsafe { __static_init_FileTimeHighFixture_154() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FileTimeHighFixture_154_get_mut() -> &'static mut u32 {
    let cell = FileTimeHighFixture_154.get_or_init(|| unsafe { __static_init_FileTimeHighFixture_154() });
    &mut (*(cell as *const FileTimeHighFixture_154_SyncCell<u32> as *mut FileTimeHighFixture_154_SyncCell<u32>)).0
}
pub unsafe fn GetSystemTimeAsFileTime_119(mut ft: *mut FILETIME) {
    (*FileTimeCalls_152_get_mut()).postfix_inc();
    (*ft).dwLowDateTime = (*FileTimeLowFixture_153_get_mut());
    (*ft).dwHighDateTime =
        (*FileTimeHighFixture_154_get_mut());
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SMUDGE_POOL_SLOTS_155_SyncCell<T>(T);
impl<T> std::ops::Deref for SMUDGE_POOL_SLOTS_155_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SMUDGE_POOL_SLOTS_155_SyncCell<T> {}
unsafe impl<T> Send for SMUDGE_POOL_SLOTS_155_SyncCell<T> {}

pub unsafe fn __static_init_SMUDGE_POOL_SLOTS_155() -> SMUDGE_POOL_SLOTS_155_SyncCell<i32> {
    SMUDGE_POOL_SLOTS_155_SyncCell(unsafe {  256
    })
}

/// The static, initialised exactly once.
pub static SMUDGE_POOL_SLOTS_155: std::sync::OnceLock<SMUDGE_POOL_SLOTS_155_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SMUDGE_POOL_SLOTS_155_get() -> &'static i32 {
    &SMUDGE_POOL_SLOTS_155.get_or_init(|| unsafe { __static_init_SMUDGE_POOL_SLOTS_155() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SMUDGE_POOL_SLOTS_155_get_mut() -> &'static mut i32 {
    let cell = SMUDGE_POOL_SLOTS_155.get_or_init(|| unsafe { __static_init_SMUDGE_POOL_SLOTS_155() });
    &mut (*(cell as *const SMUDGE_POOL_SLOTS_155_SyncCell<i32> as *mut SMUDGE_POOL_SLOTS_155_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SmudgeStorage_156_SyncCell<T>(T);
impl<T> std::ops::Deref for SmudgeStorage_156_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SmudgeStorage_156_SyncCell<T> {}
unsafe impl<T> Send for SmudgeStorage_156_SyncCell<T> {}

pub unsafe fn __static_init_SmudgeStorage_156() -> SmudgeStorage_156_SyncCell<[[u8; 8]; 256]> {
    SmudgeStorage_156_SyncCell(unsafe {  [[0_u8; 8]; 256]
    })
}

/// The static, initialised exactly once.
pub static SmudgeStorage_156: std::sync::OnceLock<SmudgeStorage_156_SyncCell<[[u8; 8]; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SmudgeStorage_156_get() -> &'static [[u8; 8]; 256] {
    &SmudgeStorage_156.get_or_init(|| unsafe { __static_init_SmudgeStorage_156() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SmudgeStorage_156_get_mut() -> &'static mut [[u8; 8]; 256] {
    let cell = SmudgeStorage_156.get_or_init(|| unsafe { __static_init_SmudgeStorage_156() });
    &mut (*(cell as *const SmudgeStorage_156_SyncCell<[[u8; 8]; 256]> as *mut SmudgeStorage_156_SyncCell<[[u8; 8]; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SmudgeSlotUsed_157_SyncCell<T>(T);
impl<T> std::ops::Deref for SmudgeSlotUsed_157_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SmudgeSlotUsed_157_SyncCell<T> {}
unsafe impl<T> Send for SmudgeSlotUsed_157_SyncCell<T> {}

pub unsafe fn __static_init_SmudgeSlotUsed_157() -> SmudgeSlotUsed_157_SyncCell<[bool; 256]> {
    SmudgeSlotUsed_157_SyncCell(unsafe {  [false; 256]
    })
}

/// The static, initialised exactly once.
pub static SmudgeSlotUsed_157: std::sync::OnceLock<SmudgeSlotUsed_157_SyncCell<[bool; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SmudgeSlotUsed_157_get() -> &'static [bool; 256] {
    &SmudgeSlotUsed_157.get_or_init(|| unsafe { __static_init_SmudgeSlotUsed_157() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SmudgeSlotUsed_157_get_mut() -> &'static mut [bool; 256] {
    let cell = SmudgeSlotUsed_157.get_or_init(|| unsafe { __static_init_SmudgeSlotUsed_157() });
    &mut (*(cell as *const SmudgeSlotUsed_157_SyncCell<[bool; 256]> as *mut SmudgeSlotUsed_157_SyncCell<[bool; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AllocateCalls_93_SyncCell<T>(T);
impl<T> std::ops::Deref for AllocateCalls_93_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AllocateCalls_93_SyncCell<T> {}
unsafe impl<T> Send for AllocateCalls_93_SyncCell<T> {}

pub unsafe fn __static_init_AllocateCalls_93() -> AllocateCalls_93_SyncCell<i32> {
    AllocateCalls_93_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static AllocateCalls_93: std::sync::OnceLock<AllocateCalls_93_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AllocateCalls_93_get() -> &'static i32 {
    &AllocateCalls_93.get_or_init(|| unsafe { __static_init_AllocateCalls_93() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AllocateCalls_93_get_mut() -> &'static mut i32 {
    let cell = AllocateCalls_93.get_or_init(|| unsafe { __static_init_AllocateCalls_93() });
    &mut (*(cell as *const AllocateCalls_93_SyncCell<i32> as *mut AllocateCalls_93_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FreeCalls_94_SyncCell<T>(T);
impl<T> std::ops::Deref for FreeCalls_94_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FreeCalls_94_SyncCell<T> {}
unsafe impl<T> Send for FreeCalls_94_SyncCell<T> {}

pub unsafe fn __static_init_FreeCalls_94() -> FreeCalls_94_SyncCell<i32> {
    FreeCalls_94_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static FreeCalls_94: std::sync::OnceLock<FreeCalls_94_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FreeCalls_94_get() -> &'static i32 {
    &FreeCalls_94.get_or_init(|| unsafe { __static_init_FreeCalls_94() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FreeCalls_94_get_mut() -> &'static mut i32 {
    let cell = FreeCalls_94.get_or_init(|| unsafe { __static_init_FreeCalls_94() });
    &mut (*(cell as *const FreeCalls_94_SyncCell<i32> as *mut FreeCalls_94_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CtorCalls_95_SyncCell<T>(T);
impl<T> std::ops::Deref for CtorCalls_95_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CtorCalls_95_SyncCell<T> {}
unsafe impl<T> Send for CtorCalls_95_SyncCell<T> {}

pub unsafe fn __static_init_CtorCalls_95() -> CtorCalls_95_SyncCell<i32> {
    CtorCalls_95_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CtorCalls_95: std::sync::OnceLock<CtorCalls_95_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CtorCalls_95_get() -> &'static i32 {
    &CtorCalls_95.get_or_init(|| unsafe { __static_init_CtorCalls_95() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CtorCalls_95_get_mut() -> &'static mut i32 {
    let cell = CtorCalls_95.get_or_init(|| unsafe { __static_init_CtorCalls_95() });
    &mut (*(cell as *const CtorCalls_95_SyncCell<i32> as *mut CtorCalls_95_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastType_96_SyncCell<T>(T);
impl<T> std::ops::Deref for LastType_96_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastType_96_SyncCell<T> {}
unsafe impl<T> Send for LastType_96_SyncCell<T> {}

pub unsafe fn __static_init_LastType_96() -> LastType_96_SyncCell<SmudgeType> {
    LastType_96_SyncCell(unsafe {  SmudgeType_SMUDGE_NONE
    })
}

/// The static, initialised exactly once.
pub static LastType_96: std::sync::OnceLock<LastType_96_SyncCell<SmudgeType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastType_96_get() -> &'static SmudgeType {
    &LastType_96.get_or_init(|| unsafe { __static_init_LastType_96() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastType_96_get_mut() -> &'static mut SmudgeType {
    let cell = LastType_96.get_or_init(|| unsafe { __static_init_LastType_96() });
    &mut (*(cell as *const LastType_96_SyncCell<SmudgeType> as *mut LastType_96_SyncCell<SmudgeType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastCoord_97_SyncCell<T>(T);
impl<T> std::ops::Deref for LastCoord_97_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastCoord_97_SyncCell<T> {}
unsafe impl<T> Send for LastCoord_97_SyncCell<T> {}

pub unsafe fn __static_init_LastCoord_97() -> LastCoord_97_SyncCell<u32> {
    LastCoord_97_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static LastCoord_97: std::sync::OnceLock<LastCoord_97_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastCoord_97_get() -> &'static u32 {
    &LastCoord_97.get_or_init(|| unsafe { __static_init_LastCoord_97() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastCoord_97_get_mut() -> &'static mut u32 {
    let cell = LastCoord_97.get_or_init(|| unsafe { __static_init_LastCoord_97() });
    &mut (*(cell as *const LastCoord_97_SyncCell<u32> as *mut LastCoord_97_SyncCell<u32>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShakeScreenCalls_158_SyncCell<T>(T);
impl<T> std::ops::Deref for ShakeScreenCalls_158_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShakeScreenCalls_158_SyncCell<T> {}
unsafe impl<T> Send for ShakeScreenCalls_158_SyncCell<T> {}

pub unsafe fn __static_init_ShakeScreenCalls_158() -> ShakeScreenCalls_158_SyncCell<i32> {
    ShakeScreenCalls_158_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ShakeScreenCalls_158: std::sync::OnceLock<ShakeScreenCalls_158_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShakeScreenCalls_158_get() -> &'static i32 {
    &ShakeScreenCalls_158.get_or_init(|| unsafe { __static_init_ShakeScreenCalls_158() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShakeScreenCalls_158_get_mut() -> &'static mut i32 {
    let cell = ShakeScreenCalls_158.get_or_init(|| unsafe { __static_init_ShakeScreenCalls_158() });
    &mut (*(cell as *const ShakeScreenCalls_158_SyncCell<i32> as *mut ShakeScreenCalls_158_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShakeScreenLast_159_SyncCell<T>(T);
impl<T> std::ops::Deref for ShakeScreenLast_159_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShakeScreenLast_159_SyncCell<T> {}
unsafe impl<T> Send for ShakeScreenLast_159_SyncCell<T> {}

pub unsafe fn __static_init_ShakeScreenLast_159() -> ShakeScreenLast_159_SyncCell<i32> {
    ShakeScreenLast_159_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ShakeScreenLast_159: std::sync::OnceLock<ShakeScreenLast_159_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShakeScreenLast_159_get() -> &'static i32 {
    &ShakeScreenLast_159.get_or_init(|| unsafe { __static_init_ShakeScreenLast_159() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShakeScreenLast_159_get_mut() -> &'static mut i32 {
    let cell = ShakeScreenLast_159.get_or_init(|| unsafe { __static_init_ShakeScreenLast_159() });
    &mut (*(cell as *const ShakeScreenLast_159_SyncCell<i32> as *mut ShakeScreenLast_159_SyncCell<i32>)).0
}
pub unsafe fn Shake_The_Screen_124(mut intensity: i32) {
    (*ShakeScreenCalls_158_get_mut()).postfix_inc();
    (*ShakeScreenLast_159_get_mut()) = intensity;
}

pub unsafe fn __cpp2rust_init_globals() {
    *Facing32Table_33_get();
    *Pixel2Lepton_57_get();
    *VTable_101_get();
    *Session_1_get();
    *Frame_63_get();
    *GameActive_64_get();
    *ScenarioInit_65_get();
    *RandomPickCalls_43_get();
    *GameToPlay_0_get();
    *WhitePaletteStorage_125_get();
    *GamePaletteStorage_126_get();
    *WhitePalette_72_get();
    *GamePalette_73_get();
    *FadeCalls_89_get();
    *FadeLastPalette_90_get();
    *FadeLastTicks_91_get();
    *PlayerPtr_66_get();
    *Map_70_get();
    *Logic_71_get();
    let _ = StubMapCells_69_get().len();
    *DrawShapeCalls_74_get();
    *DrawShapeLastX_75_get();
    *DrawShapeLastY_76_get();
    *DrawShapeLastNum_77_get();
    *DrawShapeLastWindow_78_get();
    *DrawShapeLastFlags_79_get();
    *DrawShapeLastShape_80_get();
    *DrawShapeLastFading_81_get();
    *DrawShapeLastGhost_82_get();
    *DrawShapeLastObj_83_get();
    *ExplosionCalls_84_get();
    *ExplosionLastCoord_85_get();
    *ExplosionLastStrength_86_get();
    *ExplosionLastWarhead_87_get();
    *ExplosionLastSource_88_get();
    *ShortenCalls_127_get();
    *ExplosionVictim_128_get();
    *ANIM_POOL_SLOTS_129_get();
    *AnimStorage_130_get();
    *AnimSlotUsed_131_get();
    *AnimTypeSlots_133_get();
    *FixtureRegistry_134_get();
    *FixtureRegistryCount_135_get();
    *Anims_92_get();
    *GameSpeed_98_get();
    *Options_100_get();
    *CNC_Houses_144_get();
    *SoundEffectCalls_145_get();
    *SoundLastSound_146_get();
    *SoundLastCoord_147_get();
    *BuildFrameCountCalls_148_get();
    *BuildFrameCountFixture_149_get();
    *BuildFrameHeightCalls_150_get();
    *BuildFrameHeightFixture_151_get();
    *FileTimeCalls_152_get();
    *FileTimeLowFixture_153_get();
    *FileTimeHighFixture_154_get();
    *SMUDGE_POOL_SLOTS_155_get();
    *SmudgeStorage_156_get();
    *SmudgeSlotUsed_157_get();
    *AllocateCalls_93_get();
    *FreeCalls_94_get();
    *CtorCalls_95_get();
    *LastType_96_get();
    *LastCoord_97_get();
    *ShakeScreenCalls_158_get();
    *ShakeScreenLast_159_get();
}

impl AbstractClass {
    pub unsafe fn construct_0(this: *mut Self) {
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).ID).write(0);
        (&raw mut (*this).Coord).write(0_u32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
    }
}
impl ObjectClass {
    pub unsafe fn construct_0(this: *mut Self) {
        AbstractClass::construct_0(this as *mut AbstractClass);
        (&raw mut (*this).Coord).write(4294967295_u32);
        (&raw mut (*this).IsDown).write(0_u32);
        (&raw mut (*this).IsToDamage).write(0_u32);
        (&raw mut (*this).IsToDisplay).write(0_u32);
        (&raw mut (*this).IsInLimbo).write(1_u32);
        (&raw mut (*this).IsSelected).write(0_u32);
        (&raw mut (*this).IsSelectedMask).write(0_u16);
        (&raw mut (*this).IsAnimAttached).write(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Strength).write(255_i16);
        (&raw mut (*this).SaveLoadPadding_ObjectClass).write([0_u8; 16]);
        ObjectTypeClass::construct_1(&raw mut (*this).StubTypeObj, std::ptr::null());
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
    }
}
impl StageClass {
    pub unsafe fn construct_0(this: *mut Self) {
        (&raw mut (*this).Stage).write(0_u16);
        (&raw mut (*this).StageTimer).write(0_u8);
        (&raw mut (*this).Rate).write(0_u8);
    }
}
impl AnimClass {
    pub unsafe fn construct_0(this: *mut Self) {
        ObjectClass::construct_0(this as *mut ObjectClass);
        StageClass::construct_0(&raw mut (*this).Stage);
        (&raw mut (*this).Object).write(std::ptr::null_mut());
        (&raw mut (*this).SortTarget).write(0_u16);
        (&raw mut (*this).OwnerHouse).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).Loops).write(0);
        (&raw mut (*this).AnimFlags).write(0_u32);
        (&raw mut (*this).VisibleFlags).write(0_u32);
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).Delay).write(0_u8);
        (&raw mut (*this).Accum).write(0_u8);
        (&raw mut (*this).VirtualAnim).write(std::ptr::null_mut());
        (&raw mut (*this).KillTime).write(0_u64);
        (&raw mut (*this).SaveLoadPadding_AnimClass).write([0_u8; 24]);
    }
}

pub unsafe fn CNC_IsTechno_RTTI(rtti: RTTIType) -> bool {
    matches!(rtti, RTTIType_RTTI_INFANTRY | RTTIType_RTTI_UNIT | RTTIType_RTTI_AIRCRAFT | RTTIType_RTTI_BUILDING)
}

