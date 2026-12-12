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
pub type MarkType = u8;
pub const MarkType_MARK_UP: MarkType = 0;
pub const MarkType_MARK_DOWN: MarkType = 1;
pub const MarkType_MARK_CHANGE: MarkType = 2;
pub const MarkType_MARK_OVERLAP_DOWN: MarkType = 3;
pub const MarkType_MARK_OVERLAP_UP: MarkType = 4;
pub type LayerType = libc::c_char;
pub const LayerType_LAYER_NONE: LayerType = -1;
pub const LayerType_LAYER_GROUND: LayerType = 0;
pub const LayerType_LAYER_AIR: LayerType = 1;
pub const LayerType_LAYER_TOP: LayerType = 2;
pub const LayerType_LAYER_COUNT: LayerType = 3;
pub const LayerType_LAYER_FIRST: LayerType = 0;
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
pub type LandType = u8;
pub const LandType_LAND_CLEAR: LandType = 0;
pub const LandType_LAND_ROAD: LandType = 1;
pub const LandType_LAND_WATER: LandType = 2;
pub const LandType_LAND_ROCK: LandType = 3;
pub const LandType_LAND_WALL: LandType = 4;
pub const LandType_LAND_TIBERIUM: LandType = 5;
pub const LandType_LAND_BEACH: LandType = 6;
pub const LandType_LAND_COUNT: LandType = 7;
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
pub type DirType = u8;
pub const DirType_DIR_N: DirType = 0;
pub const DirType_DIR_NE: DirType = 1;
pub const DirType_DIR_E: DirType = 2;
pub const DirType_DIR_SE: DirType = 3;
pub const DirType_DIR_S: DirType = 4;
pub const DirType_DIR_SW: DirType = 5;
pub const DirType_DIR_W: DirType = 6;
pub const DirType_DIR_NW: DirType = 7;
pub const DirType_DIR_COUNT: DirType = 8;
pub type GameEnum = u8;
pub const GameEnum_GAME_NORMAL: GameEnum = 0;
pub const GameEnum_GAME_MODEM: GameEnum = 1;
pub const GameEnum_GAME_NULL_MODEM: GameEnum = 2;
pub const GameEnum_GAME_IPX: GameEnum = 3;
pub const GameEnum_GAME_INTERNET: GameEnum = 4;
pub const GameEnum_GAME_GLYPHX_MULTIPLAYER: GameEnum = 5;
pub type WindowNumberType = u8;
pub const WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;
pub type ArmorType = u8;
pub const ArmorType_ARMOR_NONE: ArmorType = 0;
pub const ArmorType_ARMOR_WOOD: ArmorType = 1;
pub const ArmorType_ARMOR_ALUMINUM: ArmorType = 2;
pub const ArmorType_ARMOR_STEEL: ArmorType = 3;
pub const ArmorType_ARMOR_CONCRETE: ArmorType = 4;
pub const ArmorType_ARMOR_COUNT: ArmorType = 5;
pub type MoveType = u8;
pub const MoveType_MOVE_OK: MoveType = 0;
pub const MoveType_MOVE_CLOAK: MoveType = 1;
pub const MoveType_MOVE_MOVING_BLOCK: MoveType = 2;
pub const MoveType_MOVE_DESTROYABLE: MoveType = 3;
pub const MoveType_MOVE_TEMP: MoveType = 4;
pub const MoveType_MOVE_NO: MoveType = 5;
pub const MoveType_MOVE_COUNT: MoveType = 6;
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
pub unsafe fn Build_Target_0(mut kind: KindType, mut value: i32) -> u16 {
    return ((((kind as u32) << (12)) | (value as u32)) as u16);
}
pub unsafe fn min_1(mut a: i32, mut b: i32) -> i32 {
    return (if ((a) < (b)) { a } else { b });
}
pub unsafe fn Cell_X_2(mut cell: i16) -> i32 {
    return ((((cell as u16) as u32) & (127_u32)) as i32);
}
pub unsafe fn Cell_Y_3(mut cell: i16) -> i32 {
    return ((((((cell as u16) as i32) >> (7)) as u32) & (127_u32)) as i32);
}
pub unsafe fn XY_Cell_4(mut x: i32, mut y: i32) -> i16 {
    return ((((x) & (127)) | (((y) & (127)) << (7))) as i16);
}
pub unsafe fn Coord_X_5(mut coord: u32) -> u16 {
    return (((coord) & (65535_u32)) as u16);
}
pub unsafe fn Coord_Y_6(mut coord: u32) -> u16 {
    return ((((coord) >> (16)) & (65535_u32)) as u16);
}
pub unsafe fn Coord_XCell_7(mut coord: u32) -> i16 {
    return ((((coord) >> (8)) & (255_u32)) as i16);
}
pub unsafe fn Coord_YCell_8(mut coord: u32) -> i16 {
    return ((((coord) >> (24)) & (255_u32)) as i16);
}
pub unsafe fn Coord_Cell_9(mut coord: u32) -> i16 {
    let mut xcell: u32 = (((coord as u32) >> (8)) & (255_u32));
    let mut ycell: u32 = (((coord as u32) >> (24)) & (255_u32));
    return ((((xcell) & (127_u32)) | (((ycell) & (127_u32)) << (7))) as i16);
}
pub unsafe fn Cell_Coord_10(mut cell: i16) -> u32 {
    let mut x: u32 = (((cell as u16) as u32) & (127_u32));
    let mut y: u32 = (((((cell as u16) as i32) >> (7)) as u32) & (127_u32));
    return (((((((256) / (2)) as u32) | ((x) << (8))) | ((((256) / (2)) << (16)) as u32))
        | ((y) << (24))) as u32);
}
pub unsafe fn Coord_Whole_11(mut coord: u32) -> u32 {
    return (((coord) & (4278255360_u32)) as u32);
}
pub unsafe fn Distance_12(mut coord1: u32, mut coord2: u32) -> i32 {
    let mut diff1: i32 =
        (((unsafe { Coord_Y_6(coord1) }) as i32) - ((unsafe { Coord_Y_6(coord2) }) as i32));
    if ((diff1) < (0)) {
        diff1 = -diff1;
    }
    let mut diff2: i32 =
        (((unsafe { Coord_X_5(coord1) }) as i32) - ((unsafe { Coord_X_5(coord2) }) as i32));
    if ((diff2) < (0)) {
        diff2 = -diff2;
    }
    if ((diff1) > (diff2)) {
        return (((diff1 as u32).wrapping_add(((diff2 as u32).wrapping_div(2_u32)))) as i32);
    }
    return (((diff2 as u32).wrapping_add(((diff1 as u32).wrapping_div(2_u32)))) as i32);
}
pub unsafe fn smudge_is_delim_14(mut c: libc::c_char, mut delim: *const libc::c_char) -> bool {
    {
        let mut i: i32 = 0;
        'loop_: while (((*delim.offset((i) as isize)) as i32) != (('\0' as libc::c_char) as i32)) {
            'for_body: {
                if (((*delim.offset((i) as isize)) as i32) == (c as i32)) {
                    return (true);
                }
            }
            i.postfix_inc();
        }
    }
    return (false);
}
pub unsafe fn smudge_strtok_15(
    mut s: *mut libc::c_char,
    mut delim: *const libc::c_char,
) -> *mut libc::c_char {
    let mut p: *mut libc::c_char = if (!((s).is_null())) {
        s
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeStrtokState_13))
    };
    if (p).is_null() {
        return std::ptr::null_mut();
    }
    'loop_: while (((*p) as i32) != (('\0' as libc::c_char) as i32))
        && (unsafe { smudge_is_delim_14((*p), delim) })
    {
        p.postfix_inc();
    }
    if (((*p) as i32) == (('\0' as libc::c_char) as i32)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeStrtokState_13)) =
            std::ptr::null_mut();
        return std::ptr::null_mut();
    }
    let mut start: *mut libc::c_char = p;
    'loop_: while (((*p) as i32) != (('\0' as libc::c_char) as i32))
        && (!(unsafe { smudge_is_delim_14((*p), delim) }))
    {
        p.postfix_inc();
    }
    if (((*p) as i32) != (('\0' as libc::c_char) as i32)) {
        (*p) = ('\0' as libc::c_char);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeStrtokState_13)) =
            p.offset((1) as isize);
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeStrtokState_13)) =
            std::ptr::null_mut();
    }
    return (start);
}
pub unsafe fn smudge_strcat_16(
    mut dst: *mut libc::c_char,
    mut src: *const libc::c_char,
) -> *mut libc::c_char {
    let mut p: *mut libc::c_char = dst;
    'loop_: while ((*p) != 0) {
        p.postfix_inc();
    }
    'loop_: while (((match ({ (*src.postfix_inc()) }, &mut (*p.postfix_inc())) {
        (__tmp_0, __tmp_1) => {
            (*__tmp_1) = __tmp_0;
            (*__tmp_1)
        }
    }) as i32)
        != (('\0' as libc::c_char) as i32))
    {}
    return (dst);
}
pub unsafe fn smudge_strcspn_17(
    mut s: *const libc::c_char,
    mut reject: *const libc::c_char,
) -> i32 {
    let mut count: i32 = 0;
    'loop_: while (((*s.offset((count) as isize)) as i32) != (('\0' as libc::c_char) as i32)) {
        'for_body: {
            {
                let mut i: i32 = 0;
                'loop_: while (((*reject.offset((i) as isize)) as i32)
                    != (('\0' as libc::c_char) as i32))
                {
                    'for_body: {
                        if (((*s.offset((count) as isize)) as i32)
                            == ((*reject.offset((i) as isize)) as i32))
                        {
                            return (count);
                        }
                    }
                    i.postfix_inc();
                }
            }
        }
        count.postfix_inc();
    }
    return (count);
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct ObjectTypeClass {
    pub IniName: [libc::c_char; 9],
    pub Name: i32,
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
    pub unsafe fn Set_Name(this: *mut Self, mut buf: *const libc::c_char) {
        let mut i: i32 = 0;
        'loop_: while ((!((buf).is_null()))
            && (((*buf.offset((i) as isize)) as i32) != (('\0' as libc::c_char) as i32)))
            && ((i) < ((::std::mem::size_of::<[libc::c_char; 9]>() as i32) - (1)))
        {
            'for_body: {
                (*this).IniName[(i) as usize] = (*buf.offset((i) as isize));
            }
            i.postfix_inc();
        }
        (*this).IniName[(i) as usize] = ('\0' as libc::c_char);
    }
}
impl DefaultConstructibleUnsafe for ObjectTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 9]);
        (&raw mut (*this).Name).write(0);
        (&raw mut (*this).IsCrushable).write((false as u32));
        (&raw mut (*this).IsStealthy).write((false as u32));
        (&raw mut (*this).IsSelectable).write((false as u32));
        (&raw mut (*this).IsLegalTarget).write((false as u32));
        (&raw mut (*this).IsInsignificant).write((false as u32));
        (&raw mut (*this).IsImmune).write((false as u32));
        (&raw mut (*this).IsFlammable).write((false as u32));
        (&raw mut (*this).IsSentient).write((false as u32));
        (&raw mut (*this).Armor).write(ArmorType_ARMOR_NONE);
        (&raw mut (*this).MaxStrength).write(0_u16);
        (&raw mut (*this).ImageData).write(std::ptr::null());
        (&raw mut (*this).RadarIcon).write(std::ptr::null());
        (*this).IniName[(0) as usize] = ('\0' as libc::c_char);
    }
}
impl DestructibleUnsafe for ObjectTypeClass {
    unsafe fn destroy(this: *mut Self) {}
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct SmudgeTypeClass {
    pub Type: SmudgeType,
    pub FullName: i32,
    pub Width: i32,
    pub Height: i32,
    pub IsCrater: u32,
    pub IsBib: u32,
}
impl DefaultConstructibleUnsafe for SmudgeTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(SmudgeType_SMUDGE_NONE);
        (&raw mut (*this).FullName).write(0);
        (&raw mut (*this).Width).write(0);
        (&raw mut (*this).Height).write(0);
        (&raw mut (*this).IsCrater).write((false as u32));
        (&raw mut (*this).IsBib).write((false as u32));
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
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct OverlayTypeClass {
    pub Type: OverlayType,
    pub FullName: i32,
    pub Land: LandType,
    pub DamageLevels: i32,
    pub DamagePoints: i32,
    pub IsTheater: u32,
    pub IsWall: u32,
    pub IsHigh: u32,
    pub IsTiberium: u32,
    pub IsWooden: u32,
    pub IsCrate: u32,
    pub IsRadarVisible: u32,
}
impl DefaultConstructibleUnsafe for OverlayTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(OverlayType_OVERLAY_NONE);
        (&raw mut (*this).FullName).write(0);
        (&raw mut (*this).Land).write(LandType_LAND_CLEAR);
        (&raw mut (*this).DamageLevels).write(0);
        (&raw mut (*this).DamagePoints).write(0);
        (&raw mut (*this).IsTheater).write((false as u32));
        (&raw mut (*this).IsWall).write((false as u32));
        (&raw mut (*this).IsHigh).write((false as u32));
        (&raw mut (*this).IsTiberium).write((false as u32));
        (&raw mut (*this).IsWooden).write((false as u32));
        (&raw mut (*this).IsCrate).write((false as u32));
        (&raw mut (*this).IsRadarVisible).write((false as u32));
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
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct GroundType {
    pub Build: bool,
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
pub struct SpecialClass {
    pub IsGross: bool,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CellClass {
    pub TType: u8,
    pub TIcon: u8,
    pub Overlay: OverlayType,
    pub OverlayData: u8,
    pub Smudge: SmudgeType,
    pub SmudgeData: u8,
    pub Owner: HousesType,
    pub Land: LandType,
    pub CellIndex: i32,
    pub RedrawCount: i32,
}
impl CellClass {
    pub unsafe fn Cell_Number(this: *const Self) -> i16 {
        return ((*this).CellIndex as i16);
    }
    pub unsafe fn Land_Type(this: *const Self) -> LandType {
        return (*this).Land;
    }
}
impl DefaultConstructibleUnsafe for CellClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).TType).write(255_u8);
        (&raw mut (*this).TIcon).write(0_u8);
        (&raw mut (*this).Overlay).write(OverlayType_OVERLAY_NONE);
        (&raw mut (*this).OverlayData).write(0_u8);
        (&raw mut (*this).Smudge).write(SmudgeType_SMUDGE_NONE);
        (&raw mut (*this).SmudgeData).write(0_u8);
        (&raw mut (*this).Owner).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).Land).write(LandType_LAND_CLEAR);
        (&raw mut (*this).CellIndex).write(0);
        (&raw mut (*this).RedrawCount).write(0);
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
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct AbstractClass {}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CopyableUnsafe)]
pub struct ObjectClass {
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
    pub Trigger: *mut ::libc::c_void,
    pub Strength: i16,
    pub ObjectPadding: [u8; 16],
}
impl ObjectClass {
    pub unsafe fn Set_Active(this: *mut Self) {
        (*this).IsActive = (true as u32);
        (*this).IsRecentlyCreated = (true as u32);
    }
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Coord).write(4294967295_u32);
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).IsRecentlyCreated).write(0_u32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
        (&raw mut (*this).IsDown).write((false as u32));
        (&raw mut (*this).IsToDamage).write((false as u32));
        (&raw mut (*this).IsToDisplay).write((false as u32));
        (&raw mut (*this).IsInLimbo).write((true as u32));
        (&raw mut (*this).IsSelected).write((false as u32));
        (&raw mut (*this).IsSelectedMask).write(0_u16);
        (&raw mut (*this).IsAnimAttached).write((false as u32));
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Trigger).write(std::ptr::null_mut());
        (&raw mut (*this).Strength).write(255_i16);
        (&raw mut (*this).ObjectPadding).write([0_u8; 16]);
    }
}
impl DestructibleUnsafe for ObjectClass {
    unsafe fn destroy(this: *mut Self) {}
}
static mut dummy_28: std::cell::LazyCell<ObjectTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static = {
            let mut __v: ObjectTypeClass = <ObjectTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            DestructibleUnsafe::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut dummy_28))
        });
        __static
    }
});
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MapClass {
    pub MapCellX: i32,
    pub MapCellY: i32,
    pub MapCellWidth: i32,
    pub MapCellHeight: i32,
    pub FlagToRedraw: i32,
    pub SubmitCount: i32,
    pub RemoveCount: i32,
    pub Array: [CellClass; 16384],
    pub Flagged: [bool; 16384],
}
impl MapClass {
    pub unsafe fn In_Radar(this: *const Self, mut cell: i16) -> bool {
        if (((cell as u32) & (61440_u32)) != 0) {
            return (false);
        }
        return (((((unsafe { Cell_X_2(cell) }) - ((*this).MapCellX)) as u32)
            < ((*this).MapCellWidth as u32))
            && ((((unsafe { Cell_Y_3(cell) }) - ((*this).MapCellY)) as u32)
                < ((*this).MapCellHeight as u32)));
    }
    pub unsafe fn operator_index_3(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return &mut ((*this).Array[(cell) as usize]);
    }
    pub unsafe fn operator_index_4(this: *const Self, mut cell: i16) -> *const CellClass {
        return &((*this).Array[(cell) as usize]);
    }
    pub unsafe fn operator_index_5(this: *mut Self, mut cell: i32) -> *mut CellClass {
        return &mut ((*this).Array[(cell) as usize]);
    }
    pub unsafe fn operator_index_6(this: *const Self, mut cell: i32) -> *const CellClass {
        return &((*this).Array[(cell) as usize]);
    }
    pub unsafe fn operator_index_7(this: *mut Self, mut coord: u32) -> *mut CellClass {
        return &mut ((*this).Array[(unsafe { Coord_Cell_9(coord) }) as usize]);
    }
    pub unsafe fn operator_index_8(this: *const Self, mut coord: u32) -> *const CellClass {
        return &((*this).Array[(unsafe { Coord_Cell_9(coord) }) as usize]);
    }
    pub unsafe fn In_View(this: *const Self, mut _a0: i16) -> bool {
        return (true);
    }
    pub unsafe fn Is_Cell_Flagged(this: *const Self, mut cell: i16) -> bool {
        return ((*this).Flagged[(cell) as usize]);
    }
    pub unsafe fn Flag_Cell(this: *mut Self, mut cell: i16) {
        (*this).Flagged[(cell) as usize] = true;
    }
    pub unsafe fn Flag_To_Redraw(this: *mut Self, mut _a0: bool) {
        (*this).FlagToRedraw.postfix_inc();
    }
    pub unsafe fn Remove(this: *mut Self, mut _a0: *const ObjectClass, mut _a1: LayerType) {
        (*this).RemoveCount.postfix_inc();
    }
    pub unsafe fn Submit(this: *mut Self, mut _a0: *const ObjectClass, mut _a1: LayerType) {
        (*this).SubmitCount.postfix_inc();
    }
    pub unsafe fn Overlap_Up(this: *mut Self, mut _a0: i16, mut _a1: *const ObjectClass) {}
    pub unsafe fn Overlap_Down(this: *mut Self, mut _a0: i16, mut _a1: *const ObjectClass) {}
    pub unsafe fn Detach(this: *mut Self, mut _a0: *mut ObjectClass) {}
}
impl DefaultConstructibleUnsafe for MapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).MapCellX).write(0);
        (&raw mut (*this).MapCellY).write(0);
        (&raw mut (*this).MapCellWidth).write(128);
        (&raw mut (*this).MapCellHeight).write(128);
        (&raw mut (*this).FlagToRedraw).write(0);
        (&raw mut (*this).SubmitCount).write(0);
        (&raw mut (*this).RemoveCount).write(0);
        (&raw mut (*this).Array).write(std::array::from_fn::<_, 16384, _>(|_| {
            let mut __v: CellClass = <CellClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (&raw mut (*this).Flagged).write([false; 16384]);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((128) * (128))) {
                'for_body: {
                    (*this).Flagged[(i) as usize] = false;
                    (*this).Array[(i) as usize].CellIndex = i;
                }
                i.postfix_inc();
            }
        }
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
impl ObjectClass {
    unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        if (!(self.IsInLimbo != 0)) && (self.IsActive != 0) {
            if ((mark as i32) == (MarkType_MARK_CHANGE as i32)) {
                if (self.IsToDisplay != 0) {
                    return (false);
                }
                if (self.IsDown != 0) {
                    (unsafe { ObjectClass::Mark_For_Redraw((self as *mut ObjectClass)) });
                    return (true);
                }
                return (false);
            }
            if ((mark as i32) == (MarkType_MARK_OVERLAP_UP as i32)) {
                if (self.IsDown != 0) {
                    (unsafe {
                        let _arg0: i16 = (unsafe { Coord_Cell_9(self.Coord) });
                        let _arg1: *const ObjectClass = (self as *mut ObjectClass).cast_const();
                        MapClass::Overlap_Up(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_27)),
                            _arg0,
                            _arg1,
                        )
                    });
                    (unsafe { ObjectClass::Mark_For_Redraw((self as *mut ObjectClass)) });
                    return (true);
                }
            }
            if ((mark as i32) == (MarkType_MARK_OVERLAP_DOWN as i32)) {
                if (self.IsDown != 0) {
                    (unsafe {
                        let _arg0: i16 = (unsafe { Coord_Cell_9(self.Coord) });
                        let _arg1: *const ObjectClass = (self as *mut ObjectClass).cast_const();
                        MapClass::Overlap_Down(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_27)),
                            _arg0,
                            _arg1,
                        )
                    });
                    (unsafe { ObjectClass::Mark_For_Redraw((self as *mut ObjectClass)) });
                    return (true);
                }
            }
            if ((mark as i32) == (MarkType_MARK_DOWN as i32)) && (!(self.IsDown != 0)) {
                self.IsDown = (true as u32);
                (unsafe { ObjectClass::Mark_For_Redraw((self as *mut ObjectClass)) });
                return (true);
            }
            if ((mark as i32) == (MarkType_MARK_UP as i32)) && (self.IsDown != 0) {
                (unsafe {
                    let _arg0: i16 = (unsafe { Coord_Cell_9(self.Coord) });
                    let _arg1: *const ObjectClass = (self as *mut ObjectClass).cast_const();
                    MapClass::Overlap_Up(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_27)),
                        _arg0,
                        _arg1,
                    )
                });
                self.IsDown = (false as u32);
                return (true);
            }
        }
        return (false);
    }
}
impl ObjectClass {
    unsafe fn Limbo(&mut self) -> bool {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_22))
            && (!(self.IsInLimbo != 0))
        {
            (unsafe { ObjectClass::Unselect_All_Players((self as *mut ObjectClass)) });
            (unsafe { ObjectClass::Detach_All((self as *mut ObjectClass), true) });
            (unsafe { self.Mark(MarkType_MARK_UP) });
            (unsafe {
                let _arg0: *const ObjectClass = (self as *mut ObjectClass).cast_const();
                let _arg1: LayerType = (unsafe { self.In_Which_Layer() });
                MapClass::Remove(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_27)),
                    _arg0,
                    _arg1,
                )
            });
            (unsafe { ObjectClass::Hidden((self as *mut ObjectClass)) });
            self.IsInLimbo = (true as u32);
            self.IsToDisplay = (false as u32);
            return (true);
        }
        return (false);
    }
}
impl ObjectClass {
    unsafe fn Unlimbo(&mut self, coord: u32, _a1: DirType) -> bool {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_22))
            && (self.IsInLimbo != 0))
            && (!(self.IsDown != 0))
        {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_23)) != 0)
                || (((unsafe {
                    self.Can_Enter_Cell((unsafe { Coord_Cell_9(coord) }), FacingType_FACING_NONE)
                }) as i32)
                    == (MoveType_MOVE_OK as i32))
            {
                self.IsInLimbo = (false as u32);
                self.IsToDisplay = (false as u32);
                self.Coord = (unsafe { (*(unsafe { self.Class_Of() })).Coord_Fixup(coord) });
                if (unsafe { self.Mark(MarkType_MARK_DOWN) }) {
                    if (self.IsActive != 0) {
                        if (((unsafe { self.In_Which_Layer() }) as i32)
                            != (LayerType_LAYER_NONE as i32))
                        {
                            (unsafe {
                                let _arg0: *const ObjectClass =
                                    (self as *mut ObjectClass).cast_const();
                                let _arg1: LayerType = (unsafe { self.In_Which_Layer() });
                                MapClass::Submit(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_27,
                                    )),
                                    _arg0,
                                    _arg1,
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
}
impl ObjectClass {
    unsafe fn In_Which_Layer(&self) -> LayerType {
        return (LayerType_LAYER_GROUND);
    }
}
impl ObjectClass {
    unsafe fn Class_Of(&self) -> *const ObjectTypeClass {
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut dummy_28));
    }
}
impl ObjectClass {
    pub unsafe fn Mark_For_Redraw(this: *mut Self) {
        if !((*this).IsToDisplay != 0) {
            (*this).IsToDisplay = (true as u32);
            (unsafe {
                MapClass::Flag_To_Redraw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_27)),
                    false,
                )
            });
        }
    }
}
impl ObjectClass {
    pub unsafe fn Unselect_All_Players(this: *mut Self) {
        if (((unsafe { (*(this).cast_const()).In_Which_Layer() }) as i32)
            == (LayerType_LAYER_GROUND as i32))
        {
            (unsafe { (*this).Mark(MarkType_MARK_OVERLAP_UP) });
        }
        (*this).IsSelected = (false as u32);
        (*this).IsSelectedMask = 0_u16;
        if (((unsafe { (*(this).cast_const()).In_Which_Layer() }) as i32)
            == (LayerType_LAYER_GROUND as i32))
        {
            (unsafe { (*this).Mark(MarkType_MARK_OVERLAP_DOWN) });
        }
    }
}
impl ObjectClass {
    pub unsafe fn Detach_All(this: *mut Self, mut _a0: bool) {
        if (((unsafe { (*(this).cast_const()).In_Which_Layer() }) as i32)
            == (LayerType_LAYER_GROUND as i32))
        {
            (unsafe { (*this).Mark(MarkType_MARK_OVERLAP_UP) });
        }
        (unsafe {
            MapClass::Detach(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_27)),
                this,
            )
        });
    }
}
impl ObjectClass {
    pub unsafe fn Hidden(this: *mut Self) {}
}
impl CellClass {
    pub unsafe fn Is_Generally_Clear(this: *const Self, mut _a0: bool) -> bool {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_23)) != 0) {
            return (true);
        }
        if ((((*this).Smudge as i32) != (SmudgeType_SMUDGE_NONE as i32))
            && ((*(unsafe { SmudgeTypeClass::As_Reference((*this).Smudge) })).IsBib != 0))
            && (((*this).Owner as i32) != (HousesType_HOUSE_NONE as i32))
        {
            return (false);
        }
        if (((*this).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32))
            && ((((*this).Overlay as i32) == (OverlayType_OVERLAY_FLAG_SPOT as i32))
                || ((*(unsafe { OverlayTypeClass::As_Reference((*this).Overlay) })).IsWall != 0))
        {
            return (false);
        }
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Ground_20))
            [((*this).Land) as usize]
            .Build);
    }
}
impl CellClass {
    pub unsafe fn Spot_Index(mut coord: u32) -> i32 {
        let mut rel: u32 = ((coord) & (16711935_u32));
        if ((unsafe { Distance_12(rel, 8388736_u32) }) < (60)) {
            return (0);
        }
        let mut index: i32 = 0;
        if (((unsafe { Coord_X_5(rel) }) as i32) > (128)) {
            index |= 1;
        }
        if (((unsafe { Coord_Y_6(rel) }) as i32) > (128)) {
            index |= 2;
        }
        return ((index) + (1));
    }
}
impl CellClass {
    pub unsafe fn Redraw_Objects(this: *mut Self, mut forced: bool) {
        (*this).RedrawCount.postfix_inc();
        if (unsafe {
            MapClass::In_View(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_27)),
                (unsafe { CellClass::Cell_Number((this).cast_const()) }),
            )
        }) && ((forced)
            || (!(unsafe {
                MapClass::Is_Cell_Flagged(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_27)),
                    (unsafe { CellClass::Cell_Number((this).cast_const()) }),
                )
            })))
        {
            (unsafe {
                MapClass::Flag_Cell(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_27)),
                    (unsafe { CellClass::Cell_Number((this).cast_const()) }),
                )
            });
        }
    }
}
impl CellClass {
    pub unsafe fn Adjacent_Cell(this: *mut Self, mut face: FacingType) -> *mut CellClass {
        if ((face as i32) < (0)) || ((face as i32) >= (FacingType_FACING_COUNT as i32)) {
            return std::ptr::null_mut();
        }
        let mut cell: i32 = (((*this).CellIndex)
            + ((*std::cell::LazyCell::force_mut(&mut *&raw mut offsets_29))
                [(face as i32) as usize]));
        if ((cell) < (0)) || ((cell) >= ((128) * (128))) {
            return std::ptr::null_mut();
        }
        if (((cell as u32) & (61440_u32)) != 0) {
            return std::ptr::null_mut();
        }
        return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_27)).Array[(cell) as usize]
            as *mut CellClass);
    }
}
static mut offsets_29: std::cell::LazyCell<[i32; 8]> = std::cell::LazyCell::new(|| unsafe {
    [
        -128_i32,
        ((-128_i32) + (1)),
        1,
        ((128) + (1)),
        128,
        ((128) - (1)),
        -1_i32,
        ((-128_i32) - (1)),
    ]
});
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SmudgeHeapClass {
    pub ActiveCount: i32,
    pub Buffer: *mut ::libc::c_void,
    pub Size: i32,
    pub TotalCount: i32,
    pub FreeFlag: [bool; 256],
}
impl SmudgeHeapClass {
    pub unsafe fn Set_Heap(
        this: *mut Self,
        mut buffer: *mut ::libc::c_void,
        mut count: i32,
        mut size: i32,
    ) {
        (*this).Buffer = buffer;
        (*this).Size = size;
        (*this).TotalCount = if ((count) > (256)) { 256 } else { count };
        (*this).ActiveCount = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (256)) {
                'for_body: {
                    (*this).FreeFlag[(i) as usize] = false;
                }
                i.postfix_inc();
            }
        }
    }
    pub unsafe fn Allocate(this: *mut Self) -> *mut ::libc::c_void {
        if (((*this).ActiveCount) < ((*this).TotalCount)) {
            {
                let mut index: i32 = 0;
                'loop_: while ((index) < ((*this).TotalCount)) {
                    'for_body: {
                        if !((*this).FreeFlag[(index) as usize]) {
                            (*this).ActiveCount.postfix_inc();
                            (*this).FreeFlag[(index) as usize] = true;
                            let mut ptr: *mut ::libc::c_void = ((((*this).Buffer
                                as *mut libc::c_char)
                                .offset(((index) * ((*this).Size)) as isize))
                                as *mut ::libc::c_void);
                            {
                                let byte_0 = ptr as *mut u8;
                                for offset in 0..((*this).Size as usize) {
                                    *byte_0.offset(offset as isize) = 0 as u8;
                                }
                                ptr
                            };
                            return (ptr);
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
        return std::ptr::null_mut();
    }
    pub unsafe fn Free(this: *mut Self, mut pointer: *mut ::libc::c_void) -> i32 {
        if (!(pointer).is_null()) && ((*this).ActiveCount != 0) {
            let mut index: i32 =
                (unsafe { SmudgeHeapClass::ID((this).cast_const(), (pointer).cast_const()) });
            if (((index) >= (0)) && ((index) < ((*this).TotalCount)))
                && ((*this).FreeFlag[(index) as usize])
            {
                (*this).ActiveCount.postfix_dec();
                (*this).FreeFlag[(index) as usize] = false;
                return ((true) as i32);
            }
        }
        return ((false) as i32);
    }
    pub unsafe fn ID(this: *const Self, mut pointer: *const ::libc::c_void) -> i32 {
        if (!(pointer).is_null()) && ((*this).Size != 0) {
            return ((((((pointer as *const libc::c_char) as usize
                - ((*this).Buffer as *const libc::c_char) as usize)
                / ::std::mem::size_of::<libc::c_char>()) as i64)
                / ((*this).Size as i64)) as i32);
        }
        return (-1_i32);
    }
    pub unsafe fn Free_All(this: *mut Self) -> i32 {
        (*this).ActiveCount = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (256)) {
                'for_body: {
                    (*this).FreeFlag[(i) as usize] = false;
                }
                i.postfix_inc();
            }
        }
        return ((true) as i32);
    }
}
impl DefaultConstructibleUnsafe for SmudgeHeapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).Size).write(0);
        (&raw mut (*this).TotalCount).write(0);
        (&raw mut (*this).FreeFlag).write([false; 256]);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (256)) {
                'for_body: {
                    (*this).FreeFlag[(i) as usize] = false;
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for SmudgeHeapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SmudgeHeapClass = <SmudgeHeapClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, CopyableUnsafe)]
#[cpp_into(SmudgeType, to_SmudgeType)]
pub struct SmudgeClass {
    Class: *const SmudgeTypeClass,
    SaveLoadPadding: [u8; 8],
}
impl SmudgeClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut type_: SmudgeType,
        mut pos: u32,
        mut house: HousesType,
    ) {
        (&raw mut (*this).Class).write((unsafe { SmudgeTypeClass::As_Reference(type_) }));
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
        if ((pos) != (-1_i32 as u32)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ToOwn_31)) = house;
            if !(unsafe { (*this).Unlimbo(pos, DirType_DIR_N) }) {
                (unsafe { CNC_Smudge_Delete_This_33(this) });
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ToOwn_31)) = HousesType_HOUSE_NONE;
        }
    }
    pub unsafe fn to_SmudgeType(this: *const Self) -> SmudgeType {
        return (*(*this).Class).Type;
    }
    pub unsafe fn INI_Name() -> *mut libc::c_char {
        return (c"SMUDGE".as_ptr()).cast_mut();
    }
}
impl DefaultConstructibleUnsafe for SmudgeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
    }
}
impl DestructibleUnsafe for SmudgeClass {
    unsafe fn destroy(this: *mut Self) {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_22)) {
            (unsafe { (*this).Limbo() });
        }
    }
}
static mut VTable_32: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
static mut ToOwn_31: std::cell::LazyCell<HousesType> =
    std::cell::LazyCell::new(|| unsafe { HousesType_HOUSE_NONE });
impl SmudgeClass {
    pub unsafe fn operator_new(mut _a0: usize) -> *mut ::libc::c_void {
        let mut ptr: *mut ::libc::c_void = (unsafe {
            SmudgeHeapClass::Allocate(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Smudges_30)),
            )
        });
        if !(ptr).is_null() {
            (unsafe { ObjectClass::Set_Active(&raw mut (*(ptr as *mut SmudgeClass))) });
        }
        return (ptr);
    }
}
impl SmudgeClass {
    pub unsafe fn operator_delete(mut ptr: *mut ::libc::c_void) {
        if !(ptr).is_null() {
            (*(ptr as *mut SmudgeClass)).IsActive = (false as u32);
        }
        (unsafe {
            SmudgeHeapClass::Free(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Smudges_30)),
                ((ptr as *mut SmudgeClass) as *mut ::libc::c_void),
            )
        });
    }
}
impl SmudgeClass {}
impl SmudgeClass {
    pub unsafe fn Init() {
        let mut ptr: *mut SmudgeClass = std::ptr::null_mut();
        (unsafe {
            SmudgeHeapClass::Free_All(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Smudges_30)),
            )
        });
        ptr = {
            let __p: *mut SmudgeClass = Box::leak(Box::new(<SmudgeClass>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut VTable_32)) =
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
impl SmudgeClass {
    pub unsafe fn Read_INI(mut buffer: *mut libc::c_char) {
        let mut buf: [libc::c_char; 128] = [(0 as libc::c_char); 128];
        let mut len: i32 = (((libc::strlen((buffer).cast_const())).wrapping_add(2_usize)) as i32);
        let mut tbuffer: *mut libc::c_char = buffer.offset((len) as isize);
        (unsafe {
            WWGetPrivateProfileString_34(
                (unsafe { SmudgeClass::INI_Name() }).cast_const(),
                std::ptr::null(),
                std::ptr::null(),
                tbuffer,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ShapeBufferSize_26)) - (len)),
                buffer,
            )
        });
        'loop_: while (((*tbuffer) as i32) != (('\0' as libc::c_char) as i32)) {
            let mut smudge: SmudgeType = (0 as libc::c_char);
            (unsafe {
                let _retbuffer: *mut libc::c_char = buf.as_mut_ptr();
                let _retlen: i32 = (((::std::mem::size_of::<[libc::c_char; 128]>() as usize)
                    .wrapping_sub(1_usize)) as i32);
                WWGetPrivateProfileString_34(
                    (unsafe { SmudgeClass::INI_Name() }).cast_const(),
                    (tbuffer).cast_const(),
                    std::ptr::null(),
                    _retbuffer,
                    _retlen,
                    buffer,
                )
            });
            smudge = (unsafe {
                SmudgeTypeClass::From_Name(
                    (unsafe { smudge_strtok_15(buf.as_mut_ptr(), c",".as_ptr()) }).cast_const(),
                )
            });
            if ((smudge as i32) != (SmudgeType_SMUDGE_NONE as i32)) {
                let mut ptr: *mut libc::c_char =
                    (unsafe { smudge_strtok_15(std::ptr::null_mut(), c",".as_ptr()) });
                if !(ptr).is_null() {
                    let mut data: i32 = 0;
                    let mut cell: i16 = ((unsafe { atoi_35((ptr).cast_const()) }) as i16);
                    ptr = (unsafe { smudge_strtok_15(std::ptr::null_mut(), c",".as_ptr()) });
                    if !(ptr).is_null() {
                        data = (unsafe { atoi_35((ptr).cast_const()) });
                    }
                    {
                        let __p: *mut SmudgeClass = Box::leak(Box::new(<SmudgeClass>::zero_init()));
                        SmudgeClass::construct_2(
                            __p,
                            smudge,
                            (unsafe { Cell_Coord_10(cell) }),
                            HousesType_HOUSE_NONE,
                        );
                        __p
                    };
                    if (((*(unsafe {
                        MapClass::operator_index_3(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_27)),
                            cell,
                        )
                    }))
                    .Smudge as i32)
                        == (smudge as i32))
                        && (data != 0)
                    {
                        (*(unsafe {
                            MapClass::operator_index_3(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_27)),
                                cell,
                            )
                        }))
                        .SmudgeData = (data as u8);
                    }
                }
            }
            tbuffer =
                (tbuffer).wrapping_add(
                    (libc::strlen((tbuffer).cast_const())).wrapping_add(1_usize) as usize,
                );
        }
    }
}
impl SmudgeClass {
    pub unsafe fn Write_INI(mut buffer: *mut libc::c_char) {
        let mut uname: [libc::c_char; 10] = [(0 as libc::c_char); 10];
        let mut buf: [libc::c_char; 127] = [(0 as libc::c_char); 127];
        let mut tbuffer: *mut libc::c_char = std::ptr::null_mut();
        tbuffer = buffer
            .offset((libc::strlen((buffer).cast_const())) as isize)
            .offset((2) as isize);
        (unsafe {
            let _retlen: i32 =
                ((((*std::cell::LazyCell::force_mut(&mut *&raw mut ShapeBufferSize_26)) as usize)
                    .wrapping_sub(libc::strlen((buffer).cast_const()))) as i32);
            let _profile: *mut libc::c_char = buffer;
            WWGetPrivateProfileString_34(
                (unsafe { SmudgeClass::INI_Name() }).cast_const(),
                std::ptr::null(),
                std::ptr::null(),
                tbuffer,
                _retlen,
                _profile,
            )
        });
        'loop_: while (((*tbuffer) as i32) != (('\0' as libc::c_char) as i32)) {
            (unsafe {
                WWWritePrivateProfileString_36(
                    (unsafe { SmudgeClass::INI_Name() }).cast_const(),
                    (tbuffer).cast_const(),
                    std::ptr::null(),
                    buffer,
                )
            });
            tbuffer =
                (tbuffer).wrapping_add(
                    (libc::strlen((tbuffer).cast_const())).wrapping_add(1_usize) as usize,
                );
        }
        {
            let mut index: i16 = 0_i16;
            'loop_: while ((index as i32) < ((128) * (128))) {
                'for_body: {
                    let mut ptr: *mut CellClass = std::ptr::null_mut();
                    ptr = (&mut (*(unsafe {
                        MapClass::operator_index_3(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_27)),
                            index,
                        )
                    })) as *mut CellClass);
                    if (((*ptr).Smudge as i32) != (SmudgeType_SMUDGE_NONE as i32)) {
                        let mut stype: *const SmudgeTypeClass =
                            (unsafe { SmudgeTypeClass::As_Reference((*ptr).Smudge) });
                        if !((*stype).IsBib != 0) {
                            (unsafe {
                                sprintf_37(
                                    uname.as_mut_ptr(),
                                    c"%03d".as_ptr(),
                                    Box::new([(index as i32).into()]),
                                )
                            });
                            (unsafe {
                                sprintf_37(
                                    buf.as_mut_ptr(),
                                    c"%s,%d,%d".as_ptr(),
                                    Box::new([
                                        ((*stype).IniName.as_ptr()).into(),
                                        (index as i32).into(),
                                        ((*ptr).SmudgeData as i32).into(),
                                    ]),
                                )
                            });
                            (unsafe {
                                WWWritePrivateProfileString_36(
                                    (unsafe { SmudgeClass::INI_Name() }).cast_const(),
                                    (uname.as_mut_ptr()).cast_const(),
                                    (buf.as_mut_ptr()).cast_const(),
                                    buffer,
                                )
                            });
                        }
                    }
                }
                index.postfix_inc();
            }
        }
    }
}
impl SmudgeClass {
    pub unsafe fn Disown(this: *mut Self, mut cell: i16) {
        if ((*(*this).Class).IsBib != 0) {
            {
                let mut w: i32 = 0;
                'loop_: while ((w) < ((*(*this).Class).Width)) {
                    'for_body: {
                        {
                            let mut h: i32 = 0;
                            'loop_: while ((h) < ((*(*this).Class).Height)) {
                                'for_body: {
                                    let cellptr: *mut CellClass = &mut (*(unsafe {
                                        MapClass::operator_index_5(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_27,
                                            )),
                                            (((cell as i32) + (w)) + ((h) * (128))),
                                        )
                                    }));
                                    if (((*cellptr).Overlay as i32)
                                        == (OverlayType_OVERLAY_NONE as i32))
                                        || (!((*(unsafe {
                                            OverlayTypeClass::As_Reference((*cellptr).Overlay)
                                        }))
                                        .IsWall
                                            != 0))
                                    {
                                        (*cellptr).Smudge = SmudgeType_SMUDGE_NONE;
                                        (*cellptr).SmudgeData = 0_u8;
                                        (*cellptr).Owner = HousesType_HOUSE_NONE;
                                        (unsafe {
                                            CellClass::Redraw_Objects(&raw mut (*cellptr), false)
                                        });
                                    }
                                }
                                h.postfix_inc();
                            }
                        }
                    }
                    w.postfix_inc();
                }
            }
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
pub unsafe fn stub_strupr_38(mut s: *mut libc::c_char) -> *mut libc::c_char {
    {
        let mut p: *mut libc::c_char = s;
        'loop_: while (!(p).is_null()) && ((*p) != 0) {
            'for_body: {
                if (((*p) as i32) >= (('a' as libc::c_char) as i32))
                    && (((*p) as i32) <= (('z' as libc::c_char) as i32))
                {
                    (*p) = (((((*p) as i32) - (('a' as libc::c_char) as i32))
                        + (('A' as libc::c_char) as i32))
                        as libc::c_char);
                }
            }
            p.postfix_inc();
        }
    }
    return (s);
}
pub unsafe fn stub_memicmp_39(
    mut a: *const libc::c_char,
    mut b: *const libc::c_char,
    mut n: i32,
) -> i32 {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (n)) {
            'for_body: {
                let mut ca: libc::c_char = (*a.offset((i) as isize));
                let mut cb: libc::c_char = (*b.offset((i) as isize));
                if ((ca as i32) >= (('A' as libc::c_char) as i32))
                    && ((ca as i32) <= (('Z' as libc::c_char) as i32))
                {
                    ca = ((((ca as i32) - (('A' as libc::c_char) as i32))
                        + (('a' as libc::c_char) as i32))
                        as libc::c_char);
                }
                if ((cb as i32) >= (('A' as libc::c_char) as i32))
                    && ((cb as i32) <= (('Z' as libc::c_char) as i32))
                {
                    cb = ((((cb as i32) - (('A' as libc::c_char) as i32))
                        + (('a' as libc::c_char) as i32))
                        as libc::c_char);
                }
                if ((ca as i32) != (cb as i32)) {
                    return (((ca as u8) as i32) - ((cb as u8) as i32));
                }
                if ((ca as i32) == (('\0' as libc::c_char) as i32)) {
                    return (0);
                }
            }
            i.postfix_inc();
        }
    }
    return (0);
}
pub unsafe fn stub_isspace_40(mut c: libc::c_char) -> i32 {
    return ((((((((c as i32) == ((' ' as libc::c_char) as i32))
        || ((c as i32) == (('\t' as libc::c_char) as i32)))
        || ((c as i32) == (('\n' as libc::c_char) as i32)))
        || ((c as i32) == (('\r' as libc::c_char) as i32)))
        || ((c as i32) == (('\x0c' as libc::c_char) as i32)))
        || ((c as i32) == (('\x0b' as libc::c_char) as i32))) as i32);
}
pub unsafe fn stub_strtrim_41(mut s: *mut libc::c_char) -> *mut libc::c_char {
    if !(!(s).is_null()) {
        return (s);
    }
    let mut start: *mut libc::c_char = s;
    'loop_: while ((*start) != 0) && ((unsafe { stub_isspace_40((*start)) }) != 0) {
        start.postfix_inc();
    }
    let mut end: *mut libc::c_char = start;
    'loop_: while ((*end) != 0) {
        end.postfix_inc();
    }
    'loop_: while ((end) > (start))
        && ((unsafe { stub_isspace_40((*end.offset((-1_i32) as isize))) }) != 0)
    {
        end.postfix_dec();
    }
    let mut len: i32 =
        ((((end as usize - start as usize) / ::std::mem::size_of::<libc::c_char>()) as i64) as i32);
    if ((start) != (s)) {
        {
            let mut __tmp_0 = { (s as *mut ::libc::c_void) };
            let mut __tmp_1 = { (start as *const ::libc::c_void) };
            let mut __tmp_2 = { (len as usize) };
            if __tmp_2 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, __tmp_2)
            }
            __tmp_0
        };
    }
    (*s.offset((len) as isize)) = ('\0' as libc::c_char);
    return (s);
}
pub unsafe fn WWGetPrivateProfileString_34(
    mut section: *const libc::c_char,
    mut entry: *const libc::c_char,
    mut def: *const libc::c_char,
    mut retbuffer: *mut libc::c_char,
    mut retlen: i32,
    mut profile: *mut libc::c_char,
) -> *mut libc::c_char {
    let mut workptr: *mut libc::c_char = std::ptr::null_mut();
    let mut altworkptr: *mut libc::c_char = std::ptr::null_mut();
    let mut sec: [libc::c_char; 50] = [(0 as libc::c_char); 50];
    let mut retval: *mut libc::c_char = std::ptr::null_mut();
    let mut next: *mut libc::c_char = std::ptr::null_mut();
    let mut c: libc::c_char = (0 as libc::c_char);
    let mut c2: libc::c_char = (0 as libc::c_char);
    let mut len: i32 = 0_i32;
    let mut entrylen: i32 = 0_i32;
    let mut orig_retbuf: *mut libc::c_char = std::ptr::null_mut();
    if !(retbuffer).is_null() {
        if !(def).is_null() {
            (unsafe { strncpy_42(retbuffer, def, (retlen as usize)) });
        }
        (*retbuffer.offset(((retlen) - (1)) as isize)) = ('\0' as libc::c_char);
        orig_retbuf = retbuffer;
    }
    if (!(!(profile).is_null())) || (!(!(section).is_null())) {
        return (retbuffer);
    }
    (unsafe {
        sprintf_37(
            sec.as_mut_ptr(),
            c"[%s]".as_ptr(),
            Box::new([(section).into()]),
        )
    });
    (unsafe { stub_strupr_38(sec.as_mut_ptr()) });
    len = ((libc::strlen((sec.as_mut_ptr()).cast_const())) as i32);
    retval = profile;
    workptr = profile;
    'loop_: while true {
        workptr = (unsafe { strchr_43(workptr, (('[' as libc::c_char) as i32)) });
        if !(!(workptr).is_null()) {
            return std::ptr::null_mut();
        }
        if ((workptr) == (profile)) {
            c = ('\n' as libc::c_char);
        } else {
            c = (*(workptr.offset(-((1) as isize))));
        }
        if ((unsafe {
            stub_memicmp_39((workptr).cast_const(), (sec.as_mut_ptr()).cast_const(), len)
        }) == (0))
            && ((c as i32) == (('\n' as libc::c_char) as i32))
        {
            workptr = (workptr).wrapping_add(len as usize);
            'loop_: while ((unsafe { stub_isspace_40((*workptr)) }) != 0) {
                workptr.postfix_inc();
            }
            if ((((workptr as usize - profile as usize) / ::std::mem::size_of::<libc::c_char>())
                as i64)
                > (4_i64))
            {
                if (((*(workptr.offset(-((1) as isize)))) as i32)
                    == (('\n' as libc::c_char) as i32))
                    && (((*(workptr.offset(-((3) as isize)))) as i32)
                        == (('\n' as libc::c_char) as i32))
                {
                    workptr = (workptr).wrapping_sub((2 as i32) as usize);
                }
            }
            next = (unsafe { strchr_43(workptr, (('[' as libc::c_char) as i32)) });
            'loop_: while true {
                if !(next).is_null() {
                    c = (*(next.offset(-((1) as isize))));
                    if ((c as i32) == (('\n' as libc::c_char) as i32)) {
                        if (((*(next.offset(-((1) as isize)))) as i32)
                            == (('\n' as libc::c_char) as i32))
                            && (((*(next.offset(-((3) as isize)))) as i32)
                                == (('\n' as libc::c_char) as i32))
                        {
                            next = (next).wrapping_sub((2 as i32) as usize);
                        }
                        break;
                    }
                    next = (unsafe {
                        strchr_43(next.offset((1) as isize), (('[' as libc::c_char) as i32))
                    });
                } else {
                    next = workptr
                        .offset((libc::strlen((workptr).cast_const())) as isize)
                        .offset(-((1) as isize));
                    break;
                };
            }
            if !(entry).is_null() {
                retval = workptr;
                entrylen = ((libc::strlen(entry)) as i32);
                'loop_: while true {
                    workptr = (unsafe { strchr_43(workptr, ((*entry) as i32)) });
                    if (!(!(workptr).is_null())) || ((workptr) >= (next)) {
                        return std::ptr::null_mut();
                    }
                    c = (*(workptr.offset(-((1) as isize))));
                    c2 = (*(workptr.offset((entrylen) as isize)));
                    if (((unsafe { stub_memicmp_39((workptr).cast_const(), entry, entrylen) })
                        == (0))
                        && ((c as i32) == (('\n' as libc::c_char) as i32)))
                        && (((c2 as i32) == (('=' as libc::c_char) as i32))
                            || ((unsafe { stub_isspace_40(c2) }) != 0))
                    {
                        retval = workptr;
                        workptr = (workptr).wrapping_add(entrylen as usize);
                        workptr = (unsafe { strchr_43(workptr, (('=' as libc::c_char) as i32)) });
                        if !(workptr).is_null() {
                            altworkptr =
                                (unsafe { strchr_43(workptr, (('\r' as libc::c_char) as i32)) });
                        }
                        if ((workptr).is_null()) || ((altworkptr) < (workptr)) {
                            return (retval);
                        }
                        workptr.postfix_inc();
                        'loop_: while ((unsafe { stub_isspace_40((*workptr)) }) != 0) {
                            if ((workptr) >= (altworkptr)) {
                                return (retval);
                            }
                            workptr.postfix_inc();
                        }
                        len = ((((altworkptr as usize - workptr as usize)
                            / ::std::mem::size_of::<libc::c_char>())
                            as i64) as i32);
                        if ((len) > ((retlen) - (1))) {
                            len = ((retlen) - (1));
                        }
                        if !(retbuffer).is_null() {
                            {
                                let mut __tmp_3 = { (retbuffer as *mut ::libc::c_void) };
                                let mut __tmp_4 = { (workptr as *const ::libc::c_void) };
                                let mut __tmp_5 = { (len as usize) };
                                if __tmp_5 != 0 {
                                    ::std::ptr::copy_nonoverlapping(__tmp_4, __tmp_3, __tmp_5)
                                }
                                __tmp_3
                            };
                            (*(retbuffer.offset((len) as isize))) = ('\0' as libc::c_char);
                            (unsafe { stub_strtrim_41(retbuffer) });
                        }
                        return (retval);
                    }
                    workptr.postfix_inc();
                }
            } else {
                retval = workptr;
                if !(retbuffer).is_null() {
                    'loop_: while (!(workptr).is_null()) && ((workptr) < (next)) {
                        altworkptr =
                            (unsafe { strchr_43(workptr, (('=' as libc::c_char) as i32)) });
                        if (!(altworkptr).is_null()) && ((altworkptr) < (next)) {
                            let mut length: i32 = ((((altworkptr as usize - workptr as usize)
                                / ::std::mem::size_of::<libc::c_char>())
                                as i64) as i32);
                            if ((((((retbuffer as usize - orig_retbuf as usize)
                                / ::std::mem::size_of::<libc::c_char>())
                                as i64)
                                + (length as i64))
                                + (3_i64))
                                < (retlen as i64))
                            {
                                {
                                    let mut __tmp_6 = { (retbuffer as *mut ::libc::c_void) };
                                    let mut __tmp_7 = { (workptr as *const ::libc::c_void) };
                                    let mut __tmp_8 = { (length as usize) };
                                    if __tmp_8 != 0 {
                                        ::std::ptr::copy_nonoverlapping(__tmp_7, __tmp_6, __tmp_8)
                                    }
                                    __tmp_6
                                };
                                (*(retbuffer.offset((length) as isize))) = ('\0' as libc::c_char);
                                (unsafe { stub_strtrim_41(retbuffer) });
                                retbuffer = (retbuffer).wrapping_add(
                                    (libc::strlen((retbuffer).cast_const())).wrapping_add(1_usize)
                                        as usize,
                                );
                            } else {
                                break;
                            }
                            workptr =
                                (unsafe { strchr_43(altworkptr, (('\n' as libc::c_char) as i32)) });
                            if !(!(workptr).is_null()) {
                                break;
                            }
                            workptr.postfix_inc();
                        } else {
                            break;
                        }
                    }
                    (*retbuffer.postfix_inc()) = ('\0' as libc::c_char);
                    (*retbuffer.postfix_inc()) = ('\0' as libc::c_char);
                }
                break;
            }
        } else {
            workptr.postfix_inc();
        };
    }
    return (retval);
}
pub unsafe fn WWWritePrivateProfileString_36(
    mut section: *const libc::c_char,
    mut entry: *const libc::c_char,
    mut string: *const libc::c_char,
    mut profile: *mut libc::c_char,
) -> bool {
    let mut buffer: [libc::c_char; 250] = [(0 as libc::c_char); 250];
    let mut offset: *mut libc::c_char = std::ptr::null_mut();
    let mut next: *mut libc::c_char = std::ptr::null_mut();
    let mut c: libc::c_char = (0 as libc::c_char);
    if (!(!(profile).is_null())) || (!(!(section).is_null())) {
        return (true);
    }
    offset = (unsafe {
        WWGetPrivateProfileString_34(
            section,
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null_mut(),
            0,
            profile,
        )
    });
    if (!(!(offset).is_null())) && (!(entry).is_null()) {
        (unsafe {
            sprintf_37(
                buffer.as_mut_ptr(),
                c"\r\n[%s]\r\n".as_ptr(),
                Box::new([(section).into()]),
            )
        });
        (unsafe { smudge_strcat_16(profile, (buffer.as_mut_ptr()).cast_const()) });
    }
    if (!(offset).is_null()) && (!(!(entry).is_null())) {
        next = (unsafe { strchr_43(offset, (('[' as libc::c_char) as i32)) });
        'loop_: while true {
            if !(next).is_null() {
                c = (*(next.offset(-((1) as isize))));
                if ((c as i32) == (('\n' as libc::c_char) as i32)) {
                    if (((*(next.offset(-((1) as isize)))) as i32)
                        == (('\n' as libc::c_char) as i32))
                        && (((*(next.offset(-((3) as isize)))) as i32)
                            == (('\n' as libc::c_char) as i32))
                    {
                        next = (next).wrapping_sub((2 as i32) as usize);
                    }
                    break;
                }
                next = (unsafe {
                    strchr_43(next.offset((1) as isize), (('[' as libc::c_char) as i32))
                });
            } else {
                next = offset.offset((libc::strlen((offset).cast_const())) as isize);
                break;
            };
        }
        (unsafe { strcpy_44(offset, (next).cast_const()) });
        return (true);
    }
    offset = (unsafe {
        WWGetPrivateProfileString_34(
            section,
            entry,
            std::ptr::null(),
            std::ptr::null_mut(),
            0,
            profile,
        )
    });
    if !(offset).is_null() {
        let mut eol: i32 = (unsafe { smudge_strcspn_17((offset).cast_const(), c"\n".as_ptr()) });
        if (eol != 0) {
            (unsafe {
                let ___dest: *mut libc::c_char = offset;
                let ___src: *const libc::c_char =
                    (offset.offset((eol) as isize).offset((1) as isize)).cast_const();
                strcpy_44(___dest, ___src)
            });
        }
    } else {
        offset = (unsafe {
            WWGetPrivateProfileString_34(
                section,
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null_mut(),
                0,
                profile,
            )
        });
    }
    if (!(entry).is_null()) && (!(string).is_null()) {
        (unsafe {
            sprintf_37(
                buffer.as_mut_ptr(),
                c"%s=%s\r\n".as_ptr(),
                Box::new([(entry).into(), (string).into()]),
            )
        });
        {
            let mut __tmp_9 = {
                (offset.offset((libc::strlen((buffer.as_mut_ptr()).cast_const())) as isize)
                    as *mut ::libc::c_void)
            };
            let mut __tmp_10 = { (offset as *const ::libc::c_void) };
            let mut __tmp_11 = { (libc::strlen((offset).cast_const())).wrapping_add(1_usize) };
            if __tmp_11 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_10, __tmp_9, __tmp_11)
            }
            __tmp_9
        };
        {
            let mut __tmp_12 = { (offset as *mut ::libc::c_void) };
            let mut __tmp_13 = { (buffer.as_mut_ptr() as *const ::libc::c_void) };
            let mut __tmp_14 = { libc::strlen((buffer.as_mut_ptr()).cast_const()) };
            if __tmp_14 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_13, __tmp_12, __tmp_14)
            }
            __tmp_12
        };
    }
    return (true);
}
pub static mut SmudgeTypeRecords_18: std::cell::LazyCell<[SmudgeTypeClass; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut OverlayTypeRecords_19: std::cell::LazyCell<[OverlayTypeClass; 32]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 32, _>(|_| {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut SmudgeTypesReady_45: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut SmudgeStrtokState_13: std::cell::LazyCell<*mut libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub unsafe fn Smudge_Type_Pool_Init_46() {
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeTypesReady_45)) {
        return;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeTypesReady_45)) = true;
    let mut names: [*const libc::c_char; 15] = [
        c"CR1".as_ptr(),
        c"CR2".as_ptr(),
        c"CR3".as_ptr(),
        c"CR4".as_ptr(),
        c"CR5".as_ptr(),
        c"CR6".as_ptr(),
        c"SC1".as_ptr(),
        c"SC2".as_ptr(),
        c"SC3".as_ptr(),
        c"SC4".as_ptr(),
        c"SC5".as_ptr(),
        c"SC6".as_ptr(),
        c"BIB1".as_ptr(),
        c"BIB2".as_ptr(),
        c"BIB3".as_ptr(),
    ];
    let mut width: [i32; 15] = [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 4, 3, 2];
    let mut height: [i32; 15] = [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2];
    let mut crater: [bool; 15] = [
        true, true, true, true, true, true, false, false, false, false, false, false, false, false,
        false,
    ];
    let mut bib: [bool; 15] = [
        false, false, false, false, false, false, false, false, false, false, false, false, true,
        true, true,
    ];
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (SmudgeType_SMUDGE_COUNT as i32)) {
            'for_body: {
                let t: *mut SmudgeTypeClass =
                    &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeTypeRecords_18))
                        [(i) as usize];
                (*t).Type = ((i) as SmudgeType);
                (*t).Width = width[(i) as usize];
                (*t).Height = height[(i) as usize];
                (*t).IsCrater = (crater[(i) as usize] as u32);
                (*t).IsBib = (bib[(i) as usize] as u32);
                (unsafe { ObjectTypeClass::Set_Name(&raw mut (*t), names[(i) as usize]) });
            }
            i.postfix_inc();
        }
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (OverlayType_OVERLAY_COUNT as i32)) {
            'for_body: {
                let t: *mut OverlayTypeClass =
                    &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypeRecords_19))
                        [(i) as usize];
                (*t).Type = (*std::cell::LazyCell::force_mut(&mut *&raw mut overlays_48))
                    [(i) as usize]
                    .Type;
                (*t).Land = (*std::cell::LazyCell::force_mut(&mut *&raw mut overlays_48))
                    [(i) as usize]
                    .Land;
                (*t).IsWall = ((*std::cell::LazyCell::force_mut(&mut *&raw mut overlays_48))
                    [(i) as usize]
                    .Wall as u32);
                (*t).IsCrate = ((*std::cell::LazyCell::force_mut(&mut *&raw mut overlays_48))
                    [(i) as usize]
                    .Crate as u32);
                (*t).IsTiberium = ((*std::cell::LazyCell::force_mut(&mut *&raw mut overlays_48))
                    [(i) as usize]
                    .Tiberium as u32);
                (*t).IsCrushable = ((*std::cell::LazyCell::force_mut(&mut *&raw mut overlays_48))
                    [(i) as usize]
                    .Crushable as u32);
                (unsafe {
                    ObjectTypeClass::Set_Name(
                        &raw mut (*t),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut overlays_48))[(i) as usize]
                            .Name,
                    )
                });
            }
            i.postfix_inc();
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
pub struct OverlayInit_47 {
    pub Type: OverlayType,
    pub Name: *const libc::c_char,
    pub Land: LandType,
    pub Wall: bool,
    pub Crate: bool,
    pub Tiberium: bool,
    pub Crushable: bool,
}
static mut overlays_48: std::cell::LazyCell<[OverlayInit_47; 30]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            OverlayInit_47 {
                Type: OverlayType_OVERLAY_CONCRETE,
                Name: c"CONC".as_ptr(),
                Land: LandType_LAND_ROAD,
                Wall: false,
                Crate: false,
                Tiberium: false,
                Crushable: false,
            },
            OverlayInit_47 {
                Type: OverlayType_OVERLAY_SANDBAG_WALL,
                Name: c"SBAG".as_ptr(),
                Land: LandType_LAND_WALL,
                Wall: true,
                Crate: false,
                Tiberium: false,
                Crushable: false,
            },
            OverlayInit_47 {
                Type: OverlayType_OVERLAY_CYCLONE_WALL,
                Name: c"CYCL".as_ptr(),
                Land: LandType_LAND_WALL,
                Wall: true,
                Crate: false,
                Tiberium: false,
                Crushable: true,
            },
            OverlayInit_47 {
                Type: OverlayType_OVERLAY_BRICK_WALL,
                Name: c"BRIK".as_ptr(),
                Land: LandType_LAND_WALL,
                Wall: true,
                Crate: false,
                Tiberium: false,
                Crushable: false,
            },
            OverlayInit_47 {
                Type: OverlayType_OVERLAY_BARBWIRE_WALL,
                Name: c"BARB".as_ptr(),
                Land: LandType_LAND_WALL,
                Wall: true,
                Crate: false,
                Tiberium: false,
                Crushable: true,
            },
            OverlayInit_47 {
                Type: OverlayType_OVERLAY_WOOD_WALL,
                Name: c"WOOD".as_ptr(),
                Land: LandType_LAND_WALL,
                Wall: true,
                Crate: false,
                Tiberium: false,
                Crushable: true,
            },
            OverlayInit_47 {
                Type: OverlayType_OVERLAY_TIBERIUM1,
                Name: c"TI1".as_ptr(),
                Land: LandType_LAND_TIBERIUM,
                Wall: false,
                Crate: false,
                Tiberium: true,
                Crushable: false,
            },
            OverlayInit_47 {
                Type: OverlayType_OVERLAY_TIBERIUM2,
                Name: c"TI2".as_ptr(),
                Land: LandType_LAND_TIBERIUM,
                Wall: false,
                Crate: false,
                Tiberium: true,
                Crushable: false,
            },
            OverlayInit_47 {
                Type: OverlayType_OVERLAY_TIBERIUM3,
                Name: c"TI3".as_ptr(),
                Land: LandType_LAND_TIBERIUM,
                Wall: false,
                Crate: false,
                Tiberium: true,
                Crushable: false,
            },
            OverlayInit_47 {
                Type: OverlayType_OVERLAY_TIBERIUM4,
                Name: c"TI4".as_ptr(),
                Land: LandType_LAND_TIBERIUM,
                Wall: false,
                Crate: false,
                Tiberium: true,
                Crushable: false,
            },
            OverlayInit_47 {
                Type: OverlayType_OVERLAY_TIBERIUM5,
                Name: c"TI5".as_ptr(),
                Land: LandType_LAND_TIBERIUM,
                Wall: false,
                Crate: false,
                Tiberium: true,
                Crushable: false,
            },
            OverlayInit_47 {
                Type: OverlayType_OVERLAY_TIBERIUM6,
                Name: c"TI6".as_ptr(),
                Land: LandType_LAND_TIBERIUM,
                Wall: false,
                Crate: false,
                Tiberium: true,
                Crushable: false,
            },
            OverlayInit_47 {
                Type: OverlayType_OVERLAY_TIBERIUM7,
                Name: c"TI7".as_ptr(),
                Land: LandType_LAND_TIBERIUM,
                Wall: false,
                Crate: false,
                Tiberium: true,
                Crushable: false,
            },
            OverlayInit_47 {
                Type: OverlayType_OVERLAY_TIBERIUM8,
                Name: c"TI8".as_ptr(),
                Land: LandType_LAND_TIBERIUM,
                Wall: false,
                Crate: false,
                Tiberium: true,
                Crushable: false,
            },
            OverlayInit_47 {
                Type: OverlayType_OVERLAY_TIBERIUM9,
                Name: c"TI9".as_ptr(),
                Land: LandType_LAND_TIBERIUM,
                Wall: false,
                Crate: false,
                Tiberium: true,
                Crushable: false,
            },
            OverlayInit_47 {
                Type: OverlayType_OVERLAY_TIBERIUM10,
                Name: c"TI10".as_ptr(),
                Land: LandType_LAND_TIBERIUM,
                Wall: false,
                Crate: false,
                Tiberium: true,
                Crushable: false,
            },
            OverlayInit_47 {
                Type: OverlayType_OVERLAY_TIBERIUM11,
                Name: c"TI11".as_ptr(),
                Land: LandType_LAND_TIBERIUM,
                Wall: false,
                Crate: false,
                Tiberium: true,
                Crushable: false,
            },
            OverlayInit_47 {
                Type: OverlayType_OVERLAY_TIBERIUM12,
                Name: c"TI12".as_ptr(),
                Land: LandType_LAND_TIBERIUM,
                Wall: false,
                Crate: false,
                Tiberium: true,
                Crushable: false,
            },
            OverlayInit_47 {
                Type: OverlayType_OVERLAY_ROAD,
                Name: c"ROAD".as_ptr(),
                Land: LandType_LAND_ROAD,
                Wall: false,
                Crate: false,
                Tiberium: false,
                Crushable: false,
            },
            OverlayInit_47 {
                Type: OverlayType_OVERLAY_SQUISH,
                Name: c"SQUISH".as_ptr(),
                Land: LandType_LAND_CLEAR,
                Wall: false,
                Crate: false,
                Tiberium: false,
                Crushable: false,
            },
            OverlayInit_47 {
                Type: OverlayType_OVERLAY_V12,
                Name: c"V12".as_ptr(),
                Land: LandType_LAND_ROCK,
                Wall: false,
                Crate: false,
                Tiberium: false,
                Crushable: true,
            },
            OverlayInit_47 {
                Type: OverlayType_OVERLAY_V13,
                Name: c"V13".as_ptr(),
                Land: LandType_LAND_ROCK,
                Wall: false,
                Crate: false,
                Tiberium: false,
                Crushable: true,
            },
            OverlayInit_47 {
                Type: OverlayType_OVERLAY_V14,
                Name: c"V14".as_ptr(),
                Land: LandType_LAND_ROCK,
                Wall: false,
                Crate: false,
                Tiberium: false,
                Crushable: true,
            },
            OverlayInit_47 {
                Type: OverlayType_OVERLAY_V15,
                Name: c"V15".as_ptr(),
                Land: LandType_LAND_ROCK,
                Wall: false,
                Crate: false,
                Tiberium: false,
                Crushable: true,
            },
            OverlayInit_47 {
                Type: OverlayType_OVERLAY_V16,
                Name: c"V16".as_ptr(),
                Land: LandType_LAND_ROCK,
                Wall: false,
                Crate: false,
                Tiberium: false,
                Crushable: true,
            },
            OverlayInit_47 {
                Type: OverlayType_OVERLAY_V17,
                Name: c"V17".as_ptr(),
                Land: LandType_LAND_ROCK,
                Wall: false,
                Crate: false,
                Tiberium: false,
                Crushable: true,
            },
            OverlayInit_47 {
                Type: OverlayType_OVERLAY_V18,
                Name: c"V18".as_ptr(),
                Land: LandType_LAND_ROCK,
                Wall: false,
                Crate: false,
                Tiberium: false,
                Crushable: true,
            },
            OverlayInit_47 {
                Type: OverlayType_OVERLAY_FLAG_SPOT,
                Name: c"FPLS".as_ptr(),
                Land: LandType_LAND_CLEAR,
                Wall: false,
                Crate: false,
                Tiberium: false,
                Crushable: false,
            },
            OverlayInit_47 {
                Type: OverlayType_OVERLAY_WOOD_CRATE,
                Name: c"WCRATE".as_ptr(),
                Land: LandType_LAND_CLEAR,
                Wall: false,
                Crate: true,
                Tiberium: false,
                Crushable: false,
            },
            OverlayInit_47 {
                Type: OverlayType_OVERLAY_STEEL_CRATE,
                Name: c"SCRATE".as_ptr(),
                Land: LandType_LAND_CLEAR,
                Wall: false,
                Crate: true,
                Tiberium: false,
                Crushable: false,
            },
        ]
    });
pub unsafe fn stub_streq_nocase_49(mut a: *const libc::c_char, mut b: *const libc::c_char) -> bool {
    if (!(!(a).is_null())) || (!(!(b).is_null())) {
        return ((a) == (b));
    }
    {
        let mut i: i32 = 0;
        'loop_: while true {
            'for_body: {
                let mut ca: libc::c_char = (*a.offset((i) as isize));
                let mut cb: libc::c_char = (*b.offset((i) as isize));
                if ((ca as i32) >= (('A' as libc::c_char) as i32))
                    && ((ca as i32) <= (('Z' as libc::c_char) as i32))
                {
                    ca = ((((ca as i32) - (('A' as libc::c_char) as i32))
                        + (('a' as libc::c_char) as i32))
                        as libc::c_char);
                }
                if ((cb as i32) >= (('A' as libc::c_char) as i32))
                    && ((cb as i32) <= (('Z' as libc::c_char) as i32))
                {
                    cb = ((((cb as i32) - (('A' as libc::c_char) as i32))
                        + (('a' as libc::c_char) as i32))
                        as libc::c_char);
                }
                if ((ca as i32) != (cb as i32)) {
                    return (false);
                }
                if ((ca as i32) == (('\0' as libc::c_char) as i32)) {
                    return (true);
                }
            }
            i.postfix_inc();
        }
    }
    panic!("ub: non-void function does not return a value")
}
impl SmudgeTypeClass {
    pub unsafe fn From_Name(mut name: *const libc::c_char) -> SmudgeType {
        (unsafe { Smudge_Type_Pool_Init_46() });
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (SmudgeType_SMUDGE_COUNT as i32)) {
                'for_body: {
                    if (unsafe {
                        stub_streq_nocase_49(
                            ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut SmudgeTypeRecords_18,
                            ))[(i) as usize]
                                .IniName
                                .as_mut_ptr())
                            .cast_const(),
                            name,
                        )
                    }) {
                        return ((i) as SmudgeType);
                    }
                }
                i.postfix_inc();
            }
        }
        return (SmudgeType_SMUDGE_NONE);
    }
}
impl SmudgeTypeClass {
    pub unsafe fn As_Reference(mut type_: SmudgeType) -> *const SmudgeTypeClass {
        (unsafe { Smudge_Type_Pool_Init_46() });
        let mut index: i32 = (type_ as i32);
        if ((index) < (0)) || ((index) >= (SmudgeType_SMUDGE_COUNT as i32)) {
            index = 0;
        }
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeTypeRecords_18))
            [(index) as usize]);
    }
}
impl OverlayTypeClass {
    pub unsafe fn From_Name(mut name: *const libc::c_char) -> OverlayType {
        (unsafe { Smudge_Type_Pool_Init_46() });
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (OverlayType_OVERLAY_COUNT as i32)) {
                'for_body: {
                    if (unsafe {
                        stub_streq_nocase_49(
                            ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut OverlayTypeRecords_19,
                            ))[(i) as usize]
                                .IniName
                                .as_mut_ptr())
                            .cast_const(),
                            name,
                        )
                    }) {
                        return ((i) as OverlayType);
                    }
                }
                i.postfix_inc();
            }
        }
        return (OverlayType_OVERLAY_NONE);
    }
}
impl OverlayTypeClass {
    pub unsafe fn As_Reference(mut type_: OverlayType) -> *const OverlayTypeClass {
        (unsafe { Smudge_Type_Pool_Init_46() });
        let mut index: i32 = (type_ as i32);
        if ((index) < (0)) || ((index) >= (OverlayType_OVERLAY_COUNT as i32)) {
            index = 0;
        }
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypeRecords_19))
            [(index) as usize]);
    }
}
pub static mut Ground_20: std::cell::LazyCell<[GroundType; 7]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            GroundType { Build: true },
            GroundType { Build: true },
            GroundType { Build: false },
            GroundType { Build: false },
            GroundType { Build: false },
            GroundType { Build: true },
            GroundType { Build: true },
        ]
    });
pub static mut Special_21: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| unsafe { SpecialClass { IsGross: false } });
pub static mut GameActive_22: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut ScenarioInit_23: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut GameToPlay_24: std::cell::LazyCell<GameEnum> =
    std::cell::LazyCell::new(|| unsafe { GameEnum_GAME_NORMAL });
pub static mut CrateCount_25: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ShapeBufferSize_26: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 65536 });
pub static mut Smudges_30: std::cell::LazyCell<SmudgeHeapClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SmudgeHeapClass = <SmudgeHeapClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Map_27: std::cell::LazyCell<MapClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: MapClass = <MapClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut SmudgePool_50: std::cell::LazyCell<[u8; 22528]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 22528] });
pub unsafe fn CNC_Smudge_Delete_This_33(mut object: *mut SmudgeClass) {
    if !((object).is_null()) {
        (unsafe { (*object)() });
        (unsafe { SmudgeClass::operator_delete((object as *mut ::libc::c_void)) });
    }
}
pub unsafe fn CNC_SmudgeCpp_Pool_Init_51() {
    (unsafe {
        SmudgeHeapClass::Set_Heap(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Smudges_30)),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgePool_50)).as_mut_ptr()
                as *mut ::libc::c_void),
            256,
            (::std::mem::size_of::<SmudgeClass>() as i32),
        )
    });
}
pub unsafe fn CNC_SmudgeCpp_Pool_Slot_52(mut index: i32) -> *mut ::libc::c_void {
    if ((index) < (0)) || ((index) >= (256)) {
        return std::ptr::null_mut();
    }
    return (((*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgePool_50))
        .as_mut_ptr()
        .offset(
            (((index as usize) as u64).wrapping_mul((::std::mem::size_of::<SmudgeClass>() as u64)))
                as isize,
        )) as *mut ::libc::c_void);
}
unsafe impl AbstractClass for ObjectClass {
    unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        if (!(self.IsInLimbo != 0)) && (self.IsActive != 0) {
            if ((mark as i32) == (MarkType_MARK_CHANGE as i32)) {
                if (self.IsToDisplay != 0) {
                    return (false);
                }
                if (self.IsDown != 0) {
                    (unsafe { ObjectClass::Mark_For_Redraw((self as *mut ObjectClass)) });
                    return (true);
                }
                return (false);
            }
            if ((mark as i32) == (MarkType_MARK_OVERLAP_UP as i32)) {
                if (self.IsDown != 0) {
                    (unsafe {
                        let _arg0: i16 = (unsafe { Coord_Cell_9(self.Coord) });
                        let _arg1: *const ObjectClass = (self as *mut ObjectClass).cast_const();
                        MapClass::Overlap_Up(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_27)),
                            _arg0,
                            _arg1,
                        )
                    });
                    (unsafe { ObjectClass::Mark_For_Redraw((self as *mut ObjectClass)) });
                    return (true);
                }
            }
            if ((mark as i32) == (MarkType_MARK_OVERLAP_DOWN as i32)) {
                if (self.IsDown != 0) {
                    (unsafe {
                        let _arg0: i16 = (unsafe { Coord_Cell_9(self.Coord) });
                        let _arg1: *const ObjectClass = (self as *mut ObjectClass).cast_const();
                        MapClass::Overlap_Down(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_27)),
                            _arg0,
                            _arg1,
                        )
                    });
                    (unsafe { ObjectClass::Mark_For_Redraw((self as *mut ObjectClass)) });
                    return (true);
                }
            }
            if ((mark as i32) == (MarkType_MARK_DOWN as i32)) && (!(self.IsDown != 0)) {
                self.IsDown = (true as u32);
                (unsafe { ObjectClass::Mark_For_Redraw((self as *mut ObjectClass)) });
                return (true);
            }
            if ((mark as i32) == (MarkType_MARK_UP as i32)) && (self.IsDown != 0) {
                (unsafe {
                    let _arg0: i16 = (unsafe { Coord_Cell_9(self.Coord) });
                    let _arg1: *const ObjectClass = (self as *mut ObjectClass).cast_const();
                    MapClass::Overlap_Up(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_27)),
                        _arg0,
                        _arg1,
                    )
                });
                self.IsDown = (false as u32);
                return (true);
            }
        }
        return (false);
    }
    unsafe fn Limbo(&mut self) -> bool {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_22))
            && (!(self.IsInLimbo != 0))
        {
            (unsafe { ObjectClass::Unselect_All_Players((self as *mut ObjectClass)) });
            (unsafe { ObjectClass::Detach_All((self as *mut ObjectClass), true) });
            (unsafe { self.Mark(MarkType_MARK_UP) });
            (unsafe {
                let _arg0: *const ObjectClass = (self as *mut ObjectClass).cast_const();
                let _arg1: LayerType = (unsafe { self.In_Which_Layer() });
                MapClass::Remove(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_27)),
                    _arg0,
                    _arg1,
                )
            });
            (unsafe { ObjectClass::Hidden((self as *mut ObjectClass)) });
            self.IsInLimbo = (true as u32);
            self.IsToDisplay = (false as u32);
            return (true);
        }
        return (false);
    }
    unsafe fn Unlimbo(&mut self, coord: u32, _a1: DirType) -> bool {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_22))
            && (self.IsInLimbo != 0))
            && (!(self.IsDown != 0))
        {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_23)) != 0)
                || (((unsafe {
                    self.Can_Enter_Cell((unsafe { Coord_Cell_9(coord) }), FacingType_FACING_NONE)
                }) as i32)
                    == (MoveType_MOVE_OK as i32))
            {
                self.IsInLimbo = (false as u32);
                self.IsToDisplay = (false as u32);
                self.Coord = (unsafe { (*(unsafe { self.Class_Of() })).Coord_Fixup(coord) });
                if (unsafe { self.Mark(MarkType_MARK_DOWN) }) {
                    if (self.IsActive != 0) {
                        if (((unsafe { self.In_Which_Layer() }) as i32)
                            != (LayerType_LAYER_NONE as i32))
                        {
                            (unsafe {
                                let _arg0: *const ObjectClass =
                                    (self as *mut ObjectClass).cast_const();
                                let _arg1: LayerType = (unsafe { self.In_Which_Layer() });
                                MapClass::Submit(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_27,
                                    )),
                                    _arg0,
                                    _arg1,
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
    unsafe fn In_Which_Layer(&self) -> LayerType {
        return (LayerType_LAYER_GROUND);
    }
    unsafe fn Class_Of(&self) -> *const ObjectTypeClass {
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut dummy_28));
    }
    unsafe fn Can_Enter_Cell(&self, _a0: i16, facing: FacingType) -> MoveType {
        return (MoveType_MOVE_OK);
    }
}
unsafe impl ObjectClass for SmudgeClass {
    unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_SMUDGE;
    }
    unsafe fn Class_Of(&self) -> *const ObjectTypeClass {
        return &(*self.Class);
    }
    unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        if (unsafe { self.Mark(mark) }) {
            if ((mark as i32) == (MarkType_MARK_DOWN as i32)) {
                let origin: i16 = (unsafe { Coord_Cell_9(self.Coord) });
                {
                    let w: i32 = 0;
                    'loop_: while ((w) < ((*self.Class).Width)) {
                        'for_body: {
                            {
                                let h: i32 = 0;
                                'loop_: while ((h) < ((*self.Class).Height)) {
                                    'for_body: {
                                        let newcell: i16 =
                                            ((((origin as i32) + (w)) + ((h) * (128))) as i16);
                                        if (unsafe {
                                            MapClass::In_Radar(
                                                &raw const (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_27,
                                                )),
                                                newcell,
                                            )
                                        }) {
                                            let cell: *mut CellClass = (&mut (*(unsafe {
                                                MapClass::operator_index_3(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Map_27,
                                                    )),
                                                    newcell,
                                                )
                                            }))
                                                as *mut CellClass);
                                            if ((*self.Class).IsBib != 0) {
                                                (*cell).Smudge = (*self.Class).Type;
                                                (*cell).SmudgeData =
                                                    (((w) + ((h) * ((*self.Class).Width))) as u8);
                                                (*cell).Owner = (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut ToOwn_31,
                                                ));
                                            } else {
                                                if (unsafe {
                                                    CellClass::Is_Generally_Clear(
                                                        &raw const (*(cell).cast_const()),
                                                        false,
                                                    )
                                                }) {
                                                    if (((*self.Class).IsCrater != 0)
                                                        && (((*cell).Smudge as i32)
                                                            != (SmudgeType_SMUDGE_NONE as i32)))
                                                        && ((*(unsafe {
                                                            SmudgeTypeClass::As_Reference(
                                                                (*cell).Smudge,
                                                            )
                                                        }))
                                                        .IsCrater
                                                            != 0)
                                                    {
                                                        (*cell).SmudgeData.postfix_inc();
                                                        (*cell).SmudgeData = ((if (((*cell)
                                                            .SmudgeData
                                                            as i32)
                                                            < (4))
                                                        {
                                                            ((*cell).SmudgeData as i32)
                                                        } else {
                                                            (4)
                                                        })
                                                            as u8);
                                                    }
                                                    if (((*cell).Smudge as i32)
                                                        == (SmudgeType_SMUDGE_NONE as i32))
                                                    {
                                                        if ((*self.Class).IsCrater != 0) {
                                                            (*cell).Smudge =
                                                                (((SmudgeType_SMUDGE_CRATER1
                                                                    as i32)
                                                                    + (unsafe {
                                                                        CellClass::Spot_Index(
                                                                            self.Coord,
                                                                        )
                                                                    }))
                                                                    as SmudgeType);
                                                        } else {
                                                            (*cell).Smudge = (*self.Class).Type;
                                                        }
                                                        (*cell).SmudgeData = 0_u8;
                                                    }
                                                }
                                            }
                                            (unsafe {
                                                CellClass::Redraw_Objects(&raw mut (*cell), false)
                                            });
                                        }
                                    }
                                    h.postfix_inc();
                                }
                            }
                        }
                        w.postfix_inc();
                    }
                }
                (unsafe { CNC_Smudge_Delete_This_33((self as *mut SmudgeClass)) });
                return (true);
            }
        }
        return (false);
    }
    unsafe fn Draw_It(&mut self, _a0: i32, _a1: i32, _a2: WindowNumberType) {}
    unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        if (unsafe { self.Mark(mark) }) {
            if ((mark as i32) == (MarkType_MARK_DOWN as i32)) {
                let origin: i16 = (unsafe { Coord_Cell_9(self.Coord) });
                {
                    let w: i32 = 0;
                    'loop_: while ((w) < ((*self.Class).Width)) {
                        'for_body: {
                            {
                                let h: i32 = 0;
                                'loop_: while ((h) < ((*self.Class).Height)) {
                                    'for_body: {
                                        let newcell: i16 =
                                            ((((origin as i32) + (w)) + ((h) * (128))) as i16);
                                        if (unsafe {
                                            MapClass::In_Radar(
                                                &raw const (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_27,
                                                )),
                                                newcell,
                                            )
                                        }) {
                                            let cell: *mut CellClass = (&mut (*(unsafe {
                                                MapClass::operator_index_3(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Map_27,
                                                    )),
                                                    newcell,
                                                )
                                            }))
                                                as *mut CellClass);
                                            if ((*self.Class).IsBib != 0) {
                                                (*cell).Smudge = (*self.Class).Type;
                                                (*cell).SmudgeData =
                                                    (((w) + ((h) * ((*self.Class).Width))) as u8);
                                                (*cell).Owner = (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut ToOwn_31,
                                                ));
                                            } else {
                                                if (unsafe {
                                                    CellClass::Is_Generally_Clear(
                                                        &raw const (*(cell).cast_const()),
                                                        false,
                                                    )
                                                }) {
                                                    if (((*self.Class).IsCrater != 0)
                                                        && (((*cell).Smudge as i32)
                                                            != (SmudgeType_SMUDGE_NONE as i32)))
                                                        && ((*(unsafe {
                                                            SmudgeTypeClass::As_Reference(
                                                                (*cell).Smudge,
                                                            )
                                                        }))
                                                        .IsCrater
                                                            != 0)
                                                    {
                                                        (*cell).SmudgeData.postfix_inc();
                                                        (*cell).SmudgeData = ((if (((*cell)
                                                            .SmudgeData
                                                            as i32)
                                                            < (4))
                                                        {
                                                            ((*cell).SmudgeData as i32)
                                                        } else {
                                                            (4)
                                                        })
                                                            as u8);
                                                    }
                                                    if (((*cell).Smudge as i32)
                                                        == (SmudgeType_SMUDGE_NONE as i32))
                                                    {
                                                        if ((*self.Class).IsCrater != 0) {
                                                            (*cell).Smudge =
                                                                (((SmudgeType_SMUDGE_CRATER1
                                                                    as i32)
                                                                    + (unsafe {
                                                                        CellClass::Spot_Index(
                                                                            self.Coord,
                                                                        )
                                                                    }))
                                                                    as SmudgeType);
                                                        } else {
                                                            (*cell).Smudge = (*self.Class).Type;
                                                        }
                                                        (*cell).SmudgeData = 0_u8;
                                                    }
                                                }
                                            }
                                            (unsafe {
                                                CellClass::Redraw_Objects(&raw mut (*cell), false)
                                            });
                                        }
                                    }
                                    h.postfix_inc();
                                }
                            }
                        }
                        w.postfix_inc();
                    }
                }
                (unsafe { CNC_Smudge_Delete_This_33((self as *mut SmudgeClass)) });
                return (true);
            }
        }
        return (false);
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const VTable_32);
    std::cell::LazyCell::force(&*&raw const ToOwn_31);
    std::cell::LazyCell::force(&*&raw const SmudgeTypeRecords_18);
    std::cell::LazyCell::force(&*&raw const OverlayTypeRecords_19);
    std::cell::LazyCell::force(&*&raw const SmudgeTypesReady_45);
    std::cell::LazyCell::force(&*&raw const SmudgeStrtokState_13);
    std::cell::LazyCell::force(&*&raw const Ground_20);
    std::cell::LazyCell::force(&*&raw const Special_21);
    std::cell::LazyCell::force(&*&raw const GameActive_22);
    std::cell::LazyCell::force(&*&raw const ScenarioInit_23);
    std::cell::LazyCell::force(&*&raw const GameToPlay_24);
    std::cell::LazyCell::force(&*&raw const CrateCount_25);
    std::cell::LazyCell::force(&*&raw const ShapeBufferSize_26);
    std::cell::LazyCell::force(&*&raw const Smudges_30);
    std::cell::LazyCell::force(&*&raw const Map_27);
    std::cell::LazyCell::force(&*&raw const SmudgePool_50);
}
