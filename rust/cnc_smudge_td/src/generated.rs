use std::ffi::{c_char, c_void};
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
pub type LayerType = c_char;
pub const LayerType_LAYER_NONE: LayerType = -1;
pub const LayerType_LAYER_GROUND: LayerType = 0;
pub const LayerType_LAYER_AIR: LayerType = 1;
pub const LayerType_LAYER_TOP: LayerType = 2;
pub const LayerType_LAYER_COUNT: LayerType = 3;
pub const LayerType_LAYER_FIRST: LayerType = 0;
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
pub type LandType = u8;
pub const LandType_LAND_CLEAR: LandType = 0;
pub const LandType_LAND_ROAD: LandType = 1;
pub const LandType_LAND_WATER: LandType = 2;
pub const LandType_LAND_ROCK: LandType = 3;
pub const LandType_LAND_WALL: LandType = 4;
pub const LandType_LAND_TIBERIUM: LandType = 5;
pub const LandType_LAND_BEACH: LandType = 6;
pub const LandType_LAND_COUNT: LandType = 7;
pub type OverlayType = c_char;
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
pub unsafe fn smudge_is_delim_14(mut c: c_char, mut delim: *const c_char) -> bool {
    {
        let mut i: i32 = 0;
        'loop_: while (((*delim.offset((i) as isize)) as i32) != (('\0' as c_char) as i32)) {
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
    mut s: *mut c_char,
    mut delim: *const c_char,
) -> *mut c_char {
    let mut p: *mut c_char = if (!((s).is_null())) {
        s
    } else {
        (*SmudgeStrtokState_13_get_mut())
    };
    if (p).is_null() {
        return std::ptr::null_mut();
    }
    'loop_: while (((*p) as i32) != (('\0' as c_char) as i32))
        && (unsafe { smudge_is_delim_14((*p), delim) })
    {
        p.postfix_inc();
    }
    if (((*p) as i32) == (('\0' as c_char) as i32)) {
        (*SmudgeStrtokState_13_get_mut()) =
            std::ptr::null_mut();
        return std::ptr::null_mut();
    }
    let mut start: *mut c_char = p;
    'loop_: while (((*p) as i32) != (('\0' as c_char) as i32))
        && (!(unsafe { smudge_is_delim_14((*p), delim) }))
    {
        p.postfix_inc();
    }
    if (((*p) as i32) != (('\0' as c_char) as i32)) {
        (*p) = ('\0' as c_char);
        (*SmudgeStrtokState_13_get_mut()) =
            p.offset((1) as isize);
    } else {
        (*SmudgeStrtokState_13_get_mut()) =
            std::ptr::null_mut();
    }
    return (start);
}
pub unsafe fn smudge_strcat_16(
    mut dst: *mut c_char,
    mut src: *const c_char,
) -> *mut c_char {
    let mut p: *mut c_char = dst;
    'loop__2: while ((*p) != 0) {
        p.postfix_inc();
    }
    'loop_: while (((match ({ (*src.postfix_inc()) }, &mut (*p.postfix_inc())) {
        (__tmp_0, __tmp_1) => {
            (*__tmp_1) = __tmp_0;
            (*__tmp_1)
        }
    }) as i32)
        != (('\0' as c_char) as i32))
    {}
    return (dst);
}
pub unsafe fn smudge_strcspn_17(
    mut s: *const c_char,
    mut reject: *const c_char,
) -> i32 {
    let mut count: i32 = 0;
    'loop_: while (((*s.offset((count) as isize)) as i32) != (('\0' as c_char) as i32)) {
        'for_body: {
            {
                let mut i: i32 = 0;
                'loop__3: while (((*reject.offset((i) as isize)) as i32)
                    != (('\0' as c_char) as i32))
                {
                    'for_body_2: {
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
#[derive(Clone)]
pub struct ObjectTypeClass {
    pub IniName: [c_char; 9],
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
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,
}
impl ObjectTypeClass {
    pub unsafe fn Coord_Fixup(&self, coord: u32) -> u32 { coord }
    pub unsafe fn Get_Image_Data(&self) -> *const c_void { self.ImageData }
    pub unsafe fn Set_Name(this: *mut Self, mut buf: *const c_char) {
        let mut i: i32 = 0;
        'loop_: while ((!((buf).is_null()))
            && (((*buf.offset((i) as isize)) as i32) != (('\0' as c_char) as i32)))
            && ((i) < ((::std::mem::size_of::<[c_char; 9]>() as i32) - (1)))
        {
            'for_body: {
                (*this).IniName[(i) as usize] = (*buf.offset((i) as isize));
            }
            i.postfix_inc();
        }
        (*this).IniName[(i) as usize] = ('\0' as c_char);
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SmudgeTypeClass {
    pub IniName: [c_char; 9],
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
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,

    pub Type: SmudgeType,
    pub FullName: i32,
    pub Width: i32,
    pub Height: i32,
    pub IsCrater: u32,
    pub IsBib: u32,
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
pub struct OverlayTypeClass {
    pub IniName: [c_char; 9],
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
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,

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
#[derive(Copy, Clone, Default)]
pub struct GroundType {
    pub Build: bool,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SpecialClass {
    pub IsGross: bool,
}
#[repr(C)]
#[derive(Copy, Clone)]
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
pub unsafe fn Is_Generally_Clear(this: *const Self, mut _a0: bool) -> bool {
        if ((*ScenarioInit_23_get_mut()) != 0) {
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
        return ((*Ground_20_get_mut())
            [((*this).Land) as usize]
            .Build);
    }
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
pub unsafe fn Redraw_Objects(this: *mut Self, mut forced: bool) {
        (*this).RedrawCount.postfix_inc();
        if (unsafe {
            MapClass::In_View(
                &raw const (*Map_27_get_mut()),
                (unsafe { CellClass::Cell_Number((this).cast_const()) }),
            )
        }) && ((forced)
            || (!(unsafe {
                MapClass::Is_Cell_Flagged(
                    &raw const (*Map_27_get_mut()),
                    (unsafe { CellClass::Cell_Number((this).cast_const()) }),
                )
            })))
        {
            (unsafe {
                MapClass::Flag_Cell(
                    &raw mut (*Map_27_get_mut()),
                    (unsafe { CellClass::Cell_Number((this).cast_const()) }),
                )
            });
        }
    }
pub unsafe fn Adjacent_Cell(this: *mut Self, mut face: FacingType) -> *mut CellClass {
        if ((face as i32) < (0)) || ((face as i32) >= (FacingType_FACING_COUNT as i32)) {
            return std::ptr::null_mut();
        }
        let mut cell: i32 = (((*this).CellIndex)
            + ((*offsets_29_get_mut())
                [(face as i32) as usize]));
        if ((cell) < (0)) || ((cell) >= ((128) * (128))) {
            return std::ptr::null_mut();
        }
        if (((cell as u32) & (61440_u32)) != 0) {
            return std::ptr::null_mut();
        }
        return (&mut (*Map_27_get_mut()).Array[(cell) as usize]
            as *mut CellClass);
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
#[derive(Copy, Clone, Default)]
pub struct AbstractClass {}
#[repr(C)]
#[derive(Clone)]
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
    pub Trigger: *mut c_void,
    pub Strength: i16,
    pub ObjectPadding: [u8; 16],
}
impl ObjectClass {
pub unsafe fn Set_Active(this: *mut Self) {
        (*this).IsActive = (true as u32);
        (*this).IsRecentlyCreated = (true as u32);
    }
pub unsafe fn Mark(&mut self, mark: MarkType) -> bool {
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
                            &raw mut (*Map_27_get_mut()),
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
                            &raw mut (*Map_27_get_mut()),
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
                        &raw mut (*Map_27_get_mut()),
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
        if (*GameActive_22_get_mut())
            && (!(self.IsInLimbo != 0))
        {
            (unsafe { ObjectClass::Unselect_All_Players((self as *mut ObjectClass)) });
            (unsafe { ObjectClass::Detach_All((self as *mut ObjectClass), true) });
            (unsafe { SmudgeClass::Mark(&mut *(self as *mut ObjectClass as *mut SmudgeClass), MarkType_MARK_UP) });
            (unsafe {
                let _arg0: *const ObjectClass = (self as *mut ObjectClass).cast_const();
                let _arg1: LayerType = (unsafe { self.In_Which_Layer() });
                MapClass::Remove(
                    &raw mut (*Map_27_get_mut()),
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
        if ((*GameActive_22_get_mut())
            && (self.IsInLimbo != 0))
            && (!(self.IsDown != 0))
        {
            if ((*ScenarioInit_23_get_mut()) != 0)
                || (((unsafe {
                    self.Can_Enter_Cell((unsafe { Coord_Cell_9(coord) }), FacingType_FACING_NONE)
                }) as i32)
                    == (MoveType_MOVE_OK as i32))
            {
                self.IsInLimbo = (false as u32);
                self.IsToDisplay = (false as u32);
                self.Coord = (unsafe { (*(unsafe { self.Class_Of() })).Coord_Fixup(coord) });
                if (unsafe { SmudgeClass::Mark(&mut *(self as *mut ObjectClass as *mut SmudgeClass), MarkType_MARK_DOWN) }) {
                    if (self.IsActive != 0) {
                        if (((unsafe { self.In_Which_Layer() }) as i32)
                            != (LayerType_LAYER_NONE as i32))
                        {
                            (unsafe {
                                let _arg0: *const ObjectClass =
                                    (self as *mut ObjectClass).cast_const();
                                let _arg1: LayerType = (unsafe { self.In_Which_Layer() });
                                MapClass::Submit(
                                    &raw mut (*Map_27_get_mut()),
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
        return &(*dummy_28_get_mut());
    }
pub unsafe fn Mark_For_Redraw(this: *mut Self) {
        if !((*this).IsToDisplay != 0) {
            (*this).IsToDisplay = (true as u32);
            (unsafe {
                MapClass::Flag_To_Redraw(
                    &raw mut (*Map_27_get_mut()),
                    false,
                )
            });
        }
    }
pub unsafe fn Unselect_All_Players(this: *mut Self) {
        if (((unsafe { (*(this).cast_const()).In_Which_Layer() }) as i32)
            == (LayerType_LAYER_GROUND as i32))
        {
            (unsafe { SmudgeClass::Mark(&mut *(this as *mut SmudgeClass), MarkType_MARK_OVERLAP_UP) });
        }
        (*this).IsSelected = (false as u32);
        (*this).IsSelectedMask = 0_u16;
        if (((unsafe { (*(this).cast_const()).In_Which_Layer() }) as i32)
            == (LayerType_LAYER_GROUND as i32))
        {
            (unsafe { SmudgeClass::Mark(&mut *(this as *mut SmudgeClass), MarkType_MARK_OVERLAP_DOWN) });
        }
    }
pub unsafe fn Detach_All(this: *mut Self, mut _a0: bool) {
        if (((unsafe { (*(this).cast_const()).In_Which_Layer() }) as i32)
            == (LayerType_LAYER_GROUND as i32))
        {
            (unsafe { SmudgeClass::Mark(&mut *(this as *mut SmudgeClass), MarkType_MARK_OVERLAP_UP) });
        }
        (unsafe {
            MapClass::Detach(
                &raw mut (*Map_27_get_mut()),
                this,
            )
        });
    }
pub unsafe fn Hidden(this: *mut Self) {}
unsafe fn Can_Enter_Cell(&self, _a0: i16, facing: FacingType) -> MoveType {
        return (MoveType_MOVE_OK);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct dummy_28_SyncCell<T>(T);
impl<T> std::ops::Deref for dummy_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for dummy_28_SyncCell<T> {}
unsafe impl<T> Send for dummy_28_SyncCell<T> {}

unsafe fn __static_init_dummy_28() -> dummy_28_SyncCell<ObjectTypeClass> {
    dummy_28_SyncCell(unsafe {
    {
        let mut __static = {
            let mut __v: ObjectTypeClass = std::mem::zeroed();

            __v
        };
        __static
    }

    })
}

/// The static, initialised exactly once.
pub static dummy_28: std::sync::OnceLock<dummy_28_SyncCell<ObjectTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn dummy_28_get() -> &'static ObjectTypeClass {
    &dummy_28.get_or_init(|| unsafe { __static_init_dummy_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn dummy_28_get_mut() -> &'static mut ObjectTypeClass {
    let cell = dummy_28.get_or_init(|| unsafe { __static_init_dummy_28() });
    &mut (*(cell as *const dummy_28_SyncCell<ObjectTypeClass> as *mut dummy_28_SyncCell<ObjectTypeClass>)).0
}
#[repr(C)]
#[derive(Copy, Clone)]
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

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct offsets_29_SyncCell<T>(T);
impl<T> std::ops::Deref for offsets_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for offsets_29_SyncCell<T> {}
unsafe impl<T> Send for offsets_29_SyncCell<T> {}

unsafe fn __static_init_offsets_29() -> offsets_29_SyncCell<[i32; 8]> {
    offsets_29_SyncCell(unsafe {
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

    })
}

/// The static, initialised exactly once.
pub static offsets_29: std::sync::OnceLock<offsets_29_SyncCell<[i32; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn offsets_29_get() -> &'static [i32; 8] {
    &offsets_29.get_or_init(|| unsafe { __static_init_offsets_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn offsets_29_get_mut() -> &'static mut [i32; 8] {
    let cell = offsets_29.get_or_init(|| unsafe { __static_init_offsets_29() });
    &mut (*(cell as *const offsets_29_SyncCell<[i32; 8]> as *mut offsets_29_SyncCell<[i32; 8]>)).0
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SmudgeHeapClass {
    pub ActiveCount: i32,
    pub Buffer: *mut c_void,
    pub Size: i32,
    pub TotalCount: i32,
    pub FreeFlag: [bool; 256],
}
impl SmudgeHeapClass {
    pub unsafe fn Set_Heap(
        this: *mut Self,
        mut buffer: *mut c_void,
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
    pub unsafe fn Allocate(this: *mut Self) -> *mut c_void {
        if (((*this).ActiveCount) < ((*this).TotalCount)) {
            {
                let mut index: i32 = 0;
                'loop_: while ((index) < ((*this).TotalCount)) {
                    'for_body: {
                        if !((*this).FreeFlag[(index) as usize]) {
                            (*this).ActiveCount.postfix_inc();
                            (*this).FreeFlag[(index) as usize] = true;
                            let mut ptr: *mut c_void = ((((*this).Buffer
                                as *mut c_char)
                                .offset(((index) * ((*this).Size)) as isize))
                                as *mut c_void);
                            {
                                let mut byte_0 = ptr as *mut u8;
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
    pub unsafe fn Free(this: *mut Self, mut pointer: *mut c_void) -> i32 {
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
    pub unsafe fn ID(this: *const Self, mut pointer: *const c_void) -> i32 {
        if (!(pointer).is_null()) && ((*this).Size != 0) {
            return ((((((pointer as *const c_char) as usize
                - ((*this).Buffer as *const c_char) as usize)
                / ::std::mem::size_of::<c_char>()) as i64)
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
impl Default for SmudgeHeapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SmudgeHeapClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct SmudgeClass {
    pub Coord: u32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub BaseSaveLoadPadding: [u8; 8],
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask: u16,
    pub IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut c_void,
    pub Strength: i16,
    pub ObjectPadding: [u8; 16],

    pub Class: *const SmudgeTypeClass,
    SaveLoadPadding: [u8; 8],
}
impl SmudgeClass {
pub unsafe fn construct_1(
        this: *mut Self,
        mut type_: SmudgeType,
        mut pos: u32,
        mut house: HousesType,
    ) {
        (*this).Coord = 4294967295_u32;
        (*this).IsDown = 0;
        (*this).IsToDamage = 0;
        (*this).IsToDisplay = 0;
        (*this).IsInLimbo = 1;
        (*this).IsSelected = 0;
        (*this).IsSelectedMask = 0;
        (*this).IsAnimAttached = 0;
        (*this).Next = std::ptr::null_mut();
        (*this).Trigger = std::ptr::null_mut();
        (*this).Strength = 255;
        (&raw mut (*this).Class).write((unsafe { SmudgeTypeClass::As_Reference(type_) }));
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
        if ((pos) != (-1_i32 as u32)) {
            (*ToOwn_31_get_mut()) = house;
            if !(unsafe { ObjectClass::Unlimbo(&mut *(this as *mut ObjectClass), pos, DirType_DIR_N) }) {
                (unsafe { CNC_Smudge_Delete_This_33(this) });
            }
            (*ToOwn_31_get_mut()) = HousesType_HOUSE_NONE;
        }
    }
pub unsafe fn to_SmudgeType(this: *const Self) -> SmudgeType {
        return (*(*this).Class).Type;
    }
pub unsafe fn INI_Name() -> *mut c_char {
        return (c"SMUDGE".as_ptr()).cast_mut();
    }
pub unsafe fn operator_new(mut _a0: usize) -> *mut c_void {
        let mut ptr: *mut c_void = (unsafe {
            SmudgeHeapClass::Allocate(
                &raw mut (*Smudges_30_get_mut()),
            )
        });
        if !(ptr).is_null() {
            (unsafe { ObjectClass::Set_Active(&raw mut (*(ptr as *mut SmudgeClass)) as *mut ObjectClass) });
        }
        return (ptr);
    }
pub unsafe fn operator_delete(mut ptr: *mut c_void) {
        if !(ptr).is_null() {
            (*(ptr as *mut SmudgeClass)).IsActive = (false as u32);
        }
        (unsafe {
            SmudgeHeapClass::Free(
                &raw mut (*Smudges_30_get_mut()),
                ((ptr as *mut SmudgeClass) as *mut c_void),
            )
        });
    }
pub unsafe fn Init() {
        (unsafe {
            SmudgeHeapClass::Free_All(
                &raw mut (*Smudges_30_get_mut()),
            )
        });
    }

pub unsafe fn Read_INI(mut buffer: *mut c_char) {
        let mut buf: [c_char; 128] = [(0 as c_char); 128];
        let mut len: i32 = (((cnc_strlen((buffer).cast_const())).wrapping_add(2_usize)) as i32);
        let mut tbuffer: *mut c_char = buffer.offset((len) as isize);
        (unsafe {
            WWGetPrivateProfileString_34(
                (unsafe { SmudgeClass::INI_Name() }).cast_const(),
                std::ptr::null(),
                std::ptr::null(),
                tbuffer,
                ((*ShapeBufferSize_26_get_mut()) - (len)),
                buffer,
            )
        });
        'loop_: while (((*tbuffer) as i32) != (('\0' as c_char) as i32)) {
            let mut smudge: SmudgeType = (0 as c_char);
            (unsafe {
                let _retbuffer: *mut c_char = buf.as_mut_ptr();
                let _retlen: i32 = (((::std::mem::size_of::<[c_char; 128]>() as usize)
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
                let mut ptr: *mut c_char =
                    (unsafe { smudge_strtok_15(std::ptr::null_mut(), c",".as_ptr()) });
                if !(ptr).is_null() {
                    let mut data: i32 = 0;
                    let mut cell: i16 = ((unsafe { cnc_atoi((ptr).cast_const()) }) as i16);
                    ptr = (unsafe { smudge_strtok_15(std::ptr::null_mut(), c",".as_ptr()) });
                    if !(ptr).is_null() {
                        data = (unsafe { cnc_atoi((ptr).cast_const()) });
                    }
                    {
                        let mut __p: *mut SmudgeClass = SmudgeClass::operator_new(::std::mem::size_of::<SmudgeClass>()) as *mut SmudgeClass;
                        if !__p.is_null() {
                            SmudgeClass::construct_1(
                                __p,
                                smudge,
                                (unsafe { Cell_Coord_10(cell) }),
                                HousesType_HOUSE_NONE,
                            );
                        }
                        __p
                    };
                    if (((*(unsafe {
                        MapClass::operator_index_3(
                            &raw mut (*Map_27_get_mut()),
                            cell,
                        )
                    }))
                    .Smudge as i32)
                        == (smudge as i32))
                        && (data != 0)
                    {
                        (*(unsafe {
                            MapClass::operator_index_3(
                                &raw mut (*Map_27_get_mut()),
                                cell,
                            )
                        }))
                        .SmudgeData = (data as u8);
                    }
                }
            }
            tbuffer =
                (tbuffer).wrapping_add(
                    (cnc_strlen((tbuffer).cast_const())).wrapping_add(1_usize) as usize,
                );
        }
    }
pub unsafe fn Write_INI(mut buffer: *mut c_char) {
        let mut uname: [c_char; 10] = [(0 as c_char); 10];
        let mut buf: [c_char; 127] = [(0 as c_char); 127];
        let mut tbuffer: *mut c_char = std::ptr::null_mut();
        tbuffer = buffer
            .offset((cnc_strlen((buffer).cast_const())) as isize)
            .offset((2) as isize);
        (unsafe {
            let _retlen: i32 =
                ((((*ShapeBufferSize_26_get_mut()) as usize)
                    .wrapping_sub(cnc_strlen((buffer).cast_const()))) as i32);
            let _profile: *mut c_char = buffer;
            WWGetPrivateProfileString_34(
                (unsafe { SmudgeClass::INI_Name() }).cast_const(),
                std::ptr::null(),
                std::ptr::null(),
                tbuffer,
                _retlen,
                _profile,
            )
        });
        'loop_: while (((*tbuffer) as i32) != (('\0' as c_char) as i32)) {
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
                    (cnc_strlen((tbuffer).cast_const())).wrapping_add(1_usize) as usize,
                );
        }
        {
            let mut index: i16 = 0_i16;
            'loop_: while ((index as i32) < ((128) * (128))) {
                'for_body: {
                    let mut ptr: *mut CellClass = std::ptr::null_mut();
                    ptr = (&mut (*(unsafe {
                        MapClass::operator_index_3(
                            &raw mut (*Map_27_get_mut()),
                            index,
                        )
                    })) as *mut CellClass);
                    if (((*ptr).Smudge as i32) != (SmudgeType_SMUDGE_NONE as i32)) {
                        let mut stype: *const SmudgeTypeClass =
                            (unsafe { SmudgeTypeClass::As_Reference((*ptr).Smudge) });
                        if !((*stype).IsBib != 0) {
                            (unsafe {
                                cnc_sprintf(
                                    uname.as_mut_ptr(),
                                    c"%03d".as_ptr(),
                                    Box::new([(index as i32).into()]),
                                )
                            });
                            (unsafe {
                                cnc_sprintf(
                                    buf.as_mut_ptr(),
                                    c"%s,%d,%d".as_ptr(),
                                    Box::new([
                                        CrtArg::Str((*stype).IniName.as_ptr()),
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
pub unsafe fn Disown(this: *mut Self, mut cell: i16) {
        if ((*(*this).Class).IsBib != 0) {
            {
                let mut w: i32 = 0;
                'loop_: while ((w) < ((*(*this).Class).Width)) {
                    'for_body: {
                        {
                            let mut h: i32 = 0;
                            'loop__4: while ((h) < ((*(*this).Class).Height)) {
                                'for_body_3: {
                                    let cellptr: *mut CellClass = &mut (*(unsafe {
                                        MapClass::operator_index_5(
                                            &raw mut (*Map_27_get_mut()),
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
unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_SMUDGE;
    }
unsafe fn Class_Of(&self) -> *const ObjectTypeClass {
        return (self.Class as *const ObjectTypeClass);
    }
pub unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        if (unsafe { ObjectClass::Mark(&mut *(self as *mut SmudgeClass as *mut ObjectClass), mark) }) {
            if ((mark as i32) == (MarkType_MARK_DOWN as i32)) {
                let origin: i16 = (unsafe { Coord_Cell_9(self.Coord) });
                {
                    let mut w: i32 = 0;
                    'loop_: while ((w) < ((*self.Class).Width)) {
                        'for_body: {
                            {
                                let mut h: i32 = 0;
                                'loop__5: while ((h) < ((*self.Class).Height)) {
                                    'for_body_4: {
                                        let newcell: i16 =
                                            ((((origin as i32) + (w)) + ((h) * (128))) as i16);
                                        if (unsafe {
                                            MapClass::In_Radar(
                                                &raw const (*Map_27_get_mut()),
                                                newcell,
                                            )
                                        }) {
                                            let cell: *mut CellClass = (&mut (*(unsafe {
                                                MapClass::operator_index_3(
                                                    &raw mut (*Map_27_get_mut()),
                                                    newcell,
                                                )
                                            }))
                                                as *mut CellClass);
                                            if ((*self.Class).IsBib != 0) {
                                                (*cell).Smudge = (*self.Class).Type;
                                                (*cell).SmudgeData =
                                                    (((w) + ((h) * ((*self.Class).Width))) as u8);
                                                (*cell).Owner = (*ToOwn_31_get_mut());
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
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VTable_32_SyncCell<T>(T);
impl<T> std::ops::Deref for VTable_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VTable_32_SyncCell<T> {}
unsafe impl<T> Send for VTable_32_SyncCell<T> {}

unsafe fn __static_init_VTable_32() -> VTable_32_SyncCell<*mut c_void> {
    VTable_32_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static VTable_32: std::sync::OnceLock<VTable_32_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VTable_32_get() -> &'static *mut c_void {
    &VTable_32.get_or_init(|| unsafe { __static_init_VTable_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VTable_32_get_mut() -> &'static mut *mut c_void {
    let cell = VTable_32.get_or_init(|| unsafe { __static_init_VTable_32() });
    &mut (*(cell as *const VTable_32_SyncCell<*mut c_void> as *mut VTable_32_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ToOwn_31_SyncCell<T>(T);
impl<T> std::ops::Deref for ToOwn_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ToOwn_31_SyncCell<T> {}
unsafe impl<T> Send for ToOwn_31_SyncCell<T> {}

unsafe fn __static_init_ToOwn_31() -> ToOwn_31_SyncCell<HousesType> {
    ToOwn_31_SyncCell(unsafe {  HousesType_HOUSE_NONE
    })
}

/// The static, initialised exactly once.
pub static ToOwn_31: std::sync::OnceLock<ToOwn_31_SyncCell<HousesType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ToOwn_31_get() -> &'static HousesType {
    &ToOwn_31.get_or_init(|| unsafe { __static_init_ToOwn_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ToOwn_31_get_mut() -> &'static mut HousesType {
    let cell = ToOwn_31.get_or_init(|| unsafe { __static_init_ToOwn_31() });
    &mut (*(cell as *const ToOwn_31_SyncCell<HousesType> as *mut ToOwn_31_SyncCell<HousesType>)).0
}

const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub unsafe fn stub_strupr_38(mut s: *mut c_char) -> *mut c_char {
    {
        let mut p: *mut c_char = s;
        'loop_: while (!(p).is_null()) && ((*p) != 0) {
            'for_body: {
                if (((*p) as i32) >= (('a' as c_char) as i32))
                    && (((*p) as i32) <= (('z' as c_char) as i32))
                {
                    (*p) = (((((*p) as i32) - (('a' as c_char) as i32))
                        + (('A' as c_char) as i32))
                        as c_char);
                }
            }
            p.postfix_inc();
        }
    }
    return (s);
}
pub unsafe fn stub_memicmp_39(
    mut a: *const c_char,
    mut b: *const c_char,
    mut n: i32,
) -> i32 {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (n)) {
            'for_body: {
                let mut ca: c_char = (*a.offset((i) as isize));
                let mut cb: c_char = (*b.offset((i) as isize));
                if ((ca as i32) >= (('A' as c_char) as i32))
                    && ((ca as i32) <= (('Z' as c_char) as i32))
                {
                    ca = ((((ca as i32) - (('A' as c_char) as i32))
                        + (('a' as c_char) as i32))
                        as c_char);
                }
                if ((cb as i32) >= (('A' as c_char) as i32))
                    && ((cb as i32) <= (('Z' as c_char) as i32))
                {
                    cb = ((((cb as i32) - (('A' as c_char) as i32))
                        + (('a' as c_char) as i32))
                        as c_char);
                }
                if ((ca as i32) != (cb as i32)) {
                    return (((ca as u8) as i32) - ((cb as u8) as i32));
                }
                if ((ca as i32) == (('\0' as c_char) as i32)) {
                    return (0);
                }
            }
            i.postfix_inc();
        }
    }
    return (0);
}
pub unsafe fn stub_isspace_40(mut c: c_char) -> i32 {
    return ((((((((c as i32) == ((' ' as c_char) as i32))
        || ((c as i32) == (('\t' as c_char) as i32)))
        || ((c as i32) == (('\n' as c_char) as i32)))
        || ((c as i32) == (('\r' as c_char) as i32)))
        || ((c as i32) == (('\x0c' as c_char) as i32)))
        || ((c as i32) == (('\x0b' as c_char) as i32))) as i32);
}
pub unsafe fn stub_strtrim_41(mut s: *mut c_char) -> *mut c_char {
    if !(!(s).is_null()) {
        return (s);
    }
    let mut start: *mut c_char = s;
    'loop_: while ((*start) != 0) && ((unsafe { stub_isspace_40((*start)) }) != 0) {
        start.postfix_inc();
    }
    let mut end: *mut c_char = start;
    'loop_: while ((*end) != 0) {
        end.postfix_inc();
    }
    'loop_: while ((end) > (start))
        && ((unsafe { stub_isspace_40((*end.offset((-1_i32) as isize))) }) != 0)
    {
        end.postfix_dec();
    }
    let mut len: i32 =
        ((((end as usize - start as usize) / ::std::mem::size_of::<c_char>()) as i64) as i32);
    if ((start) != (s)) {
        {
            let mut __tmp_0 = { (s as *mut c_void) };
            let mut __tmp_1 = { (start as *const c_void) };
            let mut __tmp_2 = { (len as usize) };
            if __tmp_2 != 0 {
                ::std::ptr::copy(__tmp_1, __tmp_0, __tmp_2)
            }
            __tmp_0
        };
    }
    (*s.offset((len) as isize)) = ('\0' as c_char);
    return (s);
}
pub unsafe fn WWGetPrivateProfileString_34(
    mut section: *const c_char,
    mut entry: *const c_char,
    mut def: *const c_char,
    mut retbuffer: *mut c_char,
    mut retlen: i32,
    mut profile: *mut c_char,
) -> *mut c_char {
    let mut workptr: *mut c_char = std::ptr::null_mut();
    let mut altworkptr: *mut c_char = std::ptr::null_mut();
    let mut sec: [c_char; 50] = [(0 as c_char); 50];
    let mut retval: *mut c_char = std::ptr::null_mut();
    let mut next: *mut c_char = std::ptr::null_mut();
    let mut c: c_char = (0 as c_char);
    let mut c2: c_char = (0 as c_char);
    let mut len: i32 = 0_i32;
    let mut entrylen: i32 = 0_i32;
    let mut orig_retbuf: *mut c_char = std::ptr::null_mut();
    if !(retbuffer).is_null() {
        if !(def).is_null() {
            (unsafe { cnc_strncpy(retbuffer, def, (retlen as usize)) });
        }
        (*retbuffer.offset(((retlen) - (1)) as isize)) = ('\0' as c_char);
        orig_retbuf = retbuffer;
    }
    if (!(!(profile).is_null())) || (!(!(section).is_null())) {
        return (retbuffer);
    }
    (unsafe {
        cnc_sprintf(
            sec.as_mut_ptr(),
            c"[%s]".as_ptr(),
            Box::new([CrtArg::Str(section)]),
        )
    });
    (unsafe { stub_strupr_38(sec.as_mut_ptr()) });
    len = ((cnc_strlen((sec.as_mut_ptr()).cast_const())) as i32);
    retval = profile;
    workptr = profile;
    'loop_: while true {
        workptr = (unsafe { cnc_strchr(workptr, (('[' as c_char) as i32)) });
        if !(!(workptr).is_null()) {
            return std::ptr::null_mut();
        }
        if ((workptr) == (profile)) {
            c = ('\n' as c_char);
        } else {
            c = (*(workptr.offset(-((1) as isize))));
        }
        if ((unsafe {
            stub_memicmp_39((workptr).cast_const(), (sec.as_mut_ptr()).cast_const(), len)
        }) == (0))
            && ((c as i32) == (('\n' as c_char) as i32))
        {
            workptr = (workptr).wrapping_add(len as usize);
            'loop__6: while ((unsafe { stub_isspace_40((*workptr)) }) != 0) {
                workptr.postfix_inc();
            }
            if ((((workptr as usize - profile as usize) / ::std::mem::size_of::<c_char>())
                as i64)
                > (4_i64))
            {
                if (((*(workptr.offset(-((1) as isize)))) as i32)
                    == (('\n' as c_char) as i32))
                    && (((*(workptr.offset(-((3) as isize)))) as i32)
                        == (('\n' as c_char) as i32))
                {
                    workptr = (workptr).wrapping_sub((2 as i32) as usize);
                }
            }
            next = (unsafe { cnc_strchr(workptr, (('[' as c_char) as i32)) });
            'loop__7: while true {
                if !(next).is_null() {
                    c = (*(next.offset(-((1) as isize))));
                    if ((c as i32) == (('\n' as c_char) as i32)) {
                        if (((*(next.offset(-((1) as isize)))) as i32)
                            == (('\n' as c_char) as i32))
                            && (((*(next.offset(-((3) as isize)))) as i32)
                                == (('\n' as c_char) as i32))
                        {
                            next = (next).wrapping_sub((2 as i32) as usize);
                        }
                        break;
                    }
                    next = (unsafe {
                        cnc_strchr(next.offset((1) as isize), (('[' as c_char) as i32))
                    });
                } else {
                    next = workptr
                        .offset((cnc_strlen((workptr).cast_const())) as isize)
                        .offset(-((1) as isize));
                    break;
                };
            }
            if !(entry).is_null() {
                retval = workptr;
                entrylen = ((cnc_strlen(entry)) as i32);
                'loop__8: while true {
                    workptr = (unsafe { cnc_strchr(workptr, ((*entry) as i32)) });
                    if (!(!(workptr).is_null())) || ((workptr) >= (next)) {
                        return std::ptr::null_mut();
                    }
                    c = (*(workptr.offset(-((1) as isize))));
                    c2 = (*(workptr.offset((entrylen) as isize)));
                    if (((unsafe { stub_memicmp_39((workptr).cast_const(), entry, entrylen) })
                        == (0))
                        && ((c as i32) == (('\n' as c_char) as i32)))
                        && (((c2 as i32) == (('=' as c_char) as i32))
                            || ((unsafe { stub_isspace_40(c2) }) != 0))
                    {
                        retval = workptr;
                        workptr = (workptr).wrapping_add(entrylen as usize);
                        workptr = (unsafe { cnc_strchr(workptr, (('=' as c_char) as i32)) });
                        if !(workptr).is_null() {
                            altworkptr =
                                (unsafe { cnc_strchr(workptr, (('\r' as c_char) as i32)) });
                        }
                        if ((workptr).is_null()) || ((altworkptr) < (workptr)) {
                            return (retval);
                        }
                        workptr.postfix_inc();
                        'loop__9: while ((unsafe { stub_isspace_40((*workptr)) }) != 0) {
                            if ((workptr) >= (altworkptr)) {
                                return (retval);
                            }
                            workptr.postfix_inc();
                        }
                        len = ((((altworkptr as usize - workptr as usize)
                            / ::std::mem::size_of::<c_char>())
                            as i64) as i32);
                        if ((len) > ((retlen) - (1))) {
                            len = ((retlen) - (1));
                        }
                        if !(retbuffer).is_null() {
                            {
                                let mut __tmp_3 = { (retbuffer as *mut c_void) };
                                let mut __tmp_4 = { (workptr as *const c_void) };
                                let mut __tmp_5 = { (len as usize) };
                                if __tmp_5 != 0 {
                                    ::std::ptr::copy(__tmp_4, __tmp_3, __tmp_5)
                                }
                                __tmp_3
                            };
                            (*(retbuffer.offset((len) as isize))) = ('\0' as c_char);
                            (unsafe { stub_strtrim_41(retbuffer) });
                        }
                        return (retval);
                    }
                    workptr.postfix_inc();
                }
            } else {
                retval = workptr;
                if !(retbuffer).is_null() {
                    'loop__10: while (!(workptr).is_null()) && ((workptr) < (next)) {
                        altworkptr =
                            (unsafe { cnc_strchr(workptr, (('=' as c_char) as i32)) });
                        if (!(altworkptr).is_null()) && ((altworkptr) < (next)) {
                            let mut length: i32 = ((((altworkptr as usize - workptr as usize)
                                / ::std::mem::size_of::<c_char>())
                                as i64) as i32);
                            if ((((((retbuffer as usize - orig_retbuf as usize)
                                / ::std::mem::size_of::<c_char>())
                                as i64)
                                + (length as i64))
                                + (3_i64))
                                < (retlen as i64))
                            {
                                {
                                    let mut __tmp_6 = { (retbuffer as *mut c_void) };
                                    let mut __tmp_7 = { (workptr as *const c_void) };
                                    let mut __tmp_8 = { (length as usize) };
                                    if __tmp_8 != 0 {
                                        ::std::ptr::copy(__tmp_7, __tmp_6, __tmp_8)
                                    }
                                    __tmp_6
                                };
                                (*(retbuffer.offset((length) as isize))) = ('\0' as c_char);
                                (unsafe { stub_strtrim_41(retbuffer) });
                                retbuffer = (retbuffer).wrapping_add(
                                    (cnc_strlen((retbuffer).cast_const())).wrapping_add(1_usize)
                                        as usize,
                                );
                            } else {
                                break;
                            }
                            workptr =
                                (unsafe { cnc_strchr(altworkptr, (('\n' as c_char) as i32)) });
                            if !(!(workptr).is_null()) {
                                break;
                            }
                            workptr.postfix_inc();
                        } else {
                            break;
                        }
                    }
                    (*retbuffer.postfix_inc()) = ('\0' as c_char);
                    (*retbuffer.postfix_inc()) = ('\0' as c_char);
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
    mut section: *const c_char,
    mut entry: *const c_char,
    mut string: *const c_char,
    mut profile: *mut c_char,
) -> bool {
    let mut buffer: [c_char; 250] = [(0 as c_char); 250];
    let mut offset: *mut c_char = std::ptr::null_mut();
    let mut next: *mut c_char = std::ptr::null_mut();
    let mut c: c_char = (0 as c_char);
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
            cnc_sprintf(
                buffer.as_mut_ptr(),
                c"\r\n[%s]\r\n".as_ptr(),
                Box::new([CrtArg::Str(section)]),
            )
        });
        (unsafe { smudge_strcat_16(profile, (buffer.as_mut_ptr()).cast_const()) });
    }
    if (!(offset).is_null()) && (!(!(entry).is_null())) {
        next = (unsafe { cnc_strchr(offset, (('[' as c_char) as i32)) });
        'loop_: while true {
            if !(next).is_null() {
                c = (*(next.offset(-((1) as isize))));
                if ((c as i32) == (('\n' as c_char) as i32)) {
                    if (((*(next.offset(-((1) as isize)))) as i32)
                        == (('\n' as c_char) as i32))
                        && (((*(next.offset(-((3) as isize)))) as i32)
                            == (('\n' as c_char) as i32))
                    {
                        next = (next).wrapping_sub((2 as i32) as usize);
                    }
                    break;
                }
                next = (unsafe {
                    cnc_strchr(next.offset((1) as isize), (('[' as c_char) as i32))
                });
            } else {
                next = offset.offset((cnc_strlen((offset).cast_const())) as isize);
                break;
            };
        }
        (unsafe { cnc_strcpy(offset, (next).cast_const()) });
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
                let ___dest: *mut c_char = offset;
                let ___src: *const c_char =
                    (offset.offset((eol) as isize).offset((1) as isize)).cast_const();
                cnc_strcpy(___dest, ___src)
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
            cnc_sprintf(
                buffer.as_mut_ptr(),
                c"%s=%s\r\n".as_ptr(),
                Box::new([CrtArg::Str(entry), CrtArg::Str(string)]),
            )
        });
        {
            let mut __tmp_9 = {
                (offset.offset((cnc_strlen((buffer.as_mut_ptr()).cast_const())) as isize)
                    as *mut c_void)
            };
            let mut __tmp_10 = { (offset as *const c_void) };
            let mut __tmp_11 = { (cnc_strlen((offset).cast_const())).wrapping_add(1_usize) };
            if __tmp_11 != 0 {
                ::std::ptr::copy(__tmp_10, __tmp_9, __tmp_11)
            }
            __tmp_9
        };
        {
            let mut __tmp_12 = { (offset as *mut c_void) };
            let mut __tmp_13 = { (buffer.as_mut_ptr() as *const c_void) };
            let mut __tmp_14 = { cnc_strlen((buffer.as_mut_ptr()).cast_const()) };
            if __tmp_14 != 0 {
                ::std::ptr::copy(__tmp_13, __tmp_12, __tmp_14)
            }
            __tmp_12
        };
    }
    return (true);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SmudgeTypeRecords_18_SyncCell<T>(T);
impl<T> std::ops::Deref for SmudgeTypeRecords_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SmudgeTypeRecords_18_SyncCell<T> {}
unsafe impl<T> Send for SmudgeTypeRecords_18_SyncCell<T> {}

unsafe fn __static_init_SmudgeTypeRecords_18() -> SmudgeTypeRecords_18_SyncCell<[SmudgeTypeClass; 16]> {
    SmudgeTypeRecords_18_SyncCell(unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: SmudgeTypeClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static SmudgeTypeRecords_18: std::sync::OnceLock<SmudgeTypeRecords_18_SyncCell<[SmudgeTypeClass; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SmudgeTypeRecords_18_get() -> &'static [SmudgeTypeClass; 16] {
    &SmudgeTypeRecords_18.get_or_init(|| unsafe { __static_init_SmudgeTypeRecords_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SmudgeTypeRecords_18_get_mut() -> &'static mut [SmudgeTypeClass; 16] {
    let cell = SmudgeTypeRecords_18.get_or_init(|| unsafe { __static_init_SmudgeTypeRecords_18() });
    &mut (*(cell as *const SmudgeTypeRecords_18_SyncCell<[SmudgeTypeClass; 16]> as *mut SmudgeTypeRecords_18_SyncCell<[SmudgeTypeClass; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OverlayTypeRecords_19_SyncCell<T>(T);
impl<T> std::ops::Deref for OverlayTypeRecords_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OverlayTypeRecords_19_SyncCell<T> {}
unsafe impl<T> Send for OverlayTypeRecords_19_SyncCell<T> {}

unsafe fn __static_init_OverlayTypeRecords_19() -> OverlayTypeRecords_19_SyncCell<[OverlayTypeClass; 32]> {
    OverlayTypeRecords_19_SyncCell(unsafe {
        std::array::from_fn::<_, 32, _>(|_| {
            let mut __v: OverlayTypeClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static OverlayTypeRecords_19: std::sync::OnceLock<OverlayTypeRecords_19_SyncCell<[OverlayTypeClass; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OverlayTypeRecords_19_get() -> &'static [OverlayTypeClass; 32] {
    &OverlayTypeRecords_19.get_or_init(|| unsafe { __static_init_OverlayTypeRecords_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OverlayTypeRecords_19_get_mut() -> &'static mut [OverlayTypeClass; 32] {
    let cell = OverlayTypeRecords_19.get_or_init(|| unsafe { __static_init_OverlayTypeRecords_19() });
    &mut (*(cell as *const OverlayTypeRecords_19_SyncCell<[OverlayTypeClass; 32]> as *mut OverlayTypeRecords_19_SyncCell<[OverlayTypeClass; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SmudgeTypesReady_45_SyncCell<T>(T);
impl<T> std::ops::Deref for SmudgeTypesReady_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SmudgeTypesReady_45_SyncCell<T> {}
unsafe impl<T> Send for SmudgeTypesReady_45_SyncCell<T> {}

unsafe fn __static_init_SmudgeTypesReady_45() -> SmudgeTypesReady_45_SyncCell<bool> {
    SmudgeTypesReady_45_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static SmudgeTypesReady_45: std::sync::OnceLock<SmudgeTypesReady_45_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SmudgeTypesReady_45_get() -> &'static bool {
    &SmudgeTypesReady_45.get_or_init(|| unsafe { __static_init_SmudgeTypesReady_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SmudgeTypesReady_45_get_mut() -> &'static mut bool {
    let cell = SmudgeTypesReady_45.get_or_init(|| unsafe { __static_init_SmudgeTypesReady_45() });
    &mut (*(cell as *const SmudgeTypesReady_45_SyncCell<bool> as *mut SmudgeTypesReady_45_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SmudgeStrtokState_13_SyncCell<T>(T);
impl<T> std::ops::Deref for SmudgeStrtokState_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SmudgeStrtokState_13_SyncCell<T> {}
unsafe impl<T> Send for SmudgeStrtokState_13_SyncCell<T> {}

unsafe fn __static_init_SmudgeStrtokState_13() -> SmudgeStrtokState_13_SyncCell<*mut c_char> {
    SmudgeStrtokState_13_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static SmudgeStrtokState_13: std::sync::OnceLock<SmudgeStrtokState_13_SyncCell<*mut c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SmudgeStrtokState_13_get() -> &'static *mut c_char {
    &SmudgeStrtokState_13.get_or_init(|| unsafe { __static_init_SmudgeStrtokState_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SmudgeStrtokState_13_get_mut() -> &'static mut *mut c_char {
    let cell = SmudgeStrtokState_13.get_or_init(|| unsafe { __static_init_SmudgeStrtokState_13() });
    &mut (*(cell as *const SmudgeStrtokState_13_SyncCell<*mut c_char> as *mut SmudgeStrtokState_13_SyncCell<*mut c_char>)).0
}
pub unsafe fn Smudge_Type_Pool_Init_46() {
    if (*SmudgeTypesReady_45_get_mut()) {
        return;
    }
    (*SmudgeTypesReady_45_get_mut()) = true;
    let mut names: [*const c_char; 15] = [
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
                    &mut (*SmudgeTypeRecords_18_get_mut())
                        [(i) as usize];
                (*t).Type = ((i) as SmudgeType);
                (*t).Width = width[(i) as usize];
                (*t).Height = height[(i) as usize];
                (*t).IsCrater = (crater[(i) as usize] as u32);
                (*t).IsBib = (bib[(i) as usize] as u32);
                (unsafe { ObjectTypeClass::Set_Name(&raw mut (*t) as *mut ObjectTypeClass, names[(i) as usize]) });
            }
            i.postfix_inc();
        }
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (OverlayType_OVERLAY_COUNT as i32)) {
            'for_body: {
                let t: *mut OverlayTypeClass =
                    &mut (*OverlayTypeRecords_19_get_mut())
                        [(i) as usize];
                (*t).Type = (*overlays_48_get_mut())
                    [(i) as usize]
                    .Type;
                (*t).Land = (*overlays_48_get_mut())
                    [(i) as usize]
                    .Land;
                (*t).IsWall = ((*overlays_48_get_mut())
                    [(i) as usize]
                    .Wall as u32);
                (*t).IsCrate = ((*overlays_48_get_mut())
                    [(i) as usize]
                    .Crate as u32);
                (*t).IsTiberium = ((*overlays_48_get_mut())
                    [(i) as usize]
                    .Tiberium as u32);
                (*t).IsCrushable = ((*overlays_48_get_mut())
                    [(i) as usize]
                    .Crushable as u32);
                (unsafe {
                    ObjectTypeClass::Set_Name(&raw mut (*t) as *mut ObjectTypeClass,
                        (*overlays_48_get_mut())[(i) as usize]
                            .Name,
                    )
                });
            }
            i.postfix_inc();
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct OverlayInit_47 {
    pub Type: OverlayType,
    pub Name: *const c_char,
    pub Land: LandType,
    pub Wall: bool,
    pub Crate: bool,
    pub Tiberium: bool,
    pub Crushable: bool,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct overlays_48_SyncCell<T>(T);
impl<T> std::ops::Deref for overlays_48_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for overlays_48_SyncCell<T> {}
unsafe impl<T> Send for overlays_48_SyncCell<T> {}

unsafe fn __static_init_overlays_48() -> overlays_48_SyncCell<[OverlayInit_47; 30]> {
    overlays_48_SyncCell(unsafe {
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

    })
}

/// The static, initialised exactly once.
pub static overlays_48: std::sync::OnceLock<overlays_48_SyncCell<[OverlayInit_47; 30]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn overlays_48_get() -> &'static [OverlayInit_47; 30] {
    &overlays_48.get_or_init(|| unsafe { __static_init_overlays_48() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn overlays_48_get_mut() -> &'static mut [OverlayInit_47; 30] {
    let cell = overlays_48.get_or_init(|| unsafe { __static_init_overlays_48() });
    &mut (*(cell as *const overlays_48_SyncCell<[OverlayInit_47; 30]> as *mut overlays_48_SyncCell<[OverlayInit_47; 30]>)).0
}
pub unsafe fn stub_streq_nocase_49(mut a: *const c_char, mut b: *const c_char) -> bool {
    if (!(!(a).is_null())) || (!(!(b).is_null())) {
        return ((a) == (b));
    }
    {
        let mut i: i32 = 0;
        'loop_: while true {
            'for_body: {
                let mut ca: c_char = (*a.offset((i) as isize));
                let mut cb: c_char = (*b.offset((i) as isize));
                if ((ca as i32) >= (('A' as c_char) as i32))
                    && ((ca as i32) <= (('Z' as c_char) as i32))
                {
                    ca = ((((ca as i32) - (('A' as c_char) as i32))
                        + (('a' as c_char) as i32))
                        as c_char);
                }
                if ((cb as i32) >= (('A' as c_char) as i32))
                    && ((cb as i32) <= (('Z' as c_char) as i32))
                {
                    cb = ((((cb as i32) - (('A' as c_char) as i32))
                        + (('a' as c_char) as i32))
                        as c_char);
                }
                if ((ca as i32) != (cb as i32)) {
                    return (false);
                }
                if ((ca as i32) == (('\0' as c_char) as i32)) {
                    return (true);
                }
            }
            i.postfix_inc();
        }
    }
    panic!("ub: non-void function does not return a value")
}
impl SmudgeTypeClass {
pub unsafe fn From_Name(mut name: *const c_char) -> SmudgeType {
        (unsafe { Smudge_Type_Pool_Init_46() });
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (SmudgeType_SMUDGE_COUNT as i32)) {
                'for_body: {
                    if (unsafe {
                        stub_streq_nocase_49(
                            ((*SmudgeTypeRecords_18_get_mut())[(i) as usize]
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
pub unsafe fn As_Reference(mut type_: SmudgeType) -> *const SmudgeTypeClass {
        (unsafe { Smudge_Type_Pool_Init_46() });
        let mut index: i32 = (type_ as i32);
        if ((index) < (0)) || ((index) >= (SmudgeType_SMUDGE_COUNT as i32)) {
            index = 0;
        }
        return &((*SmudgeTypeRecords_18_get_mut())
            [(index) as usize]);
    }
}

impl OverlayTypeClass {
pub unsafe fn From_Name(mut name: *const c_char) -> OverlayType {
        (unsafe { Smudge_Type_Pool_Init_46() });
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (OverlayType_OVERLAY_COUNT as i32)) {
                'for_body: {
                    if (unsafe {
                        stub_streq_nocase_49(
                            ((*OverlayTypeRecords_19_get_mut())[(i) as usize]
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
pub unsafe fn As_Reference(mut type_: OverlayType) -> *const OverlayTypeClass {
        (unsafe { Smudge_Type_Pool_Init_46() });
        let mut index: i32 = (type_ as i32);
        if ((index) < (0)) || ((index) >= (OverlayType_OVERLAY_COUNT as i32)) {
            index = 0;
        }
        return &((*OverlayTypeRecords_19_get_mut())
            [(index) as usize]);
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Ground_20_SyncCell<T>(T);
impl<T> std::ops::Deref for Ground_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Ground_20_SyncCell<T> {}
unsafe impl<T> Send for Ground_20_SyncCell<T> {}

unsafe fn __static_init_Ground_20() -> Ground_20_SyncCell<[GroundType; 7]> {
    Ground_20_SyncCell(unsafe {
        [
            GroundType { Build: true },
            GroundType { Build: true },
            GroundType { Build: false },
            GroundType { Build: false },
            GroundType { Build: false },
            GroundType { Build: true },
            GroundType { Build: true },
        ]

    })
}

/// The static, initialised exactly once.
pub static Ground_20: std::sync::OnceLock<Ground_20_SyncCell<[GroundType; 7]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Ground_20_get() -> &'static [GroundType; 7] {
    &Ground_20.get_or_init(|| unsafe { __static_init_Ground_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Ground_20_get_mut() -> &'static mut [GroundType; 7] {
    let cell = Ground_20.get_or_init(|| unsafe { __static_init_Ground_20() });
    &mut (*(cell as *const Ground_20_SyncCell<[GroundType; 7]> as *mut Ground_20_SyncCell<[GroundType; 7]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Special_21_SyncCell<T>(T);
impl<T> std::ops::Deref for Special_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Special_21_SyncCell<T> {}
unsafe impl<T> Send for Special_21_SyncCell<T> {}

unsafe fn __static_init_Special_21() -> Special_21_SyncCell<SpecialClass> {
    Special_21_SyncCell(unsafe {  SpecialClass { IsGross: false }
    })
}

/// The static, initialised exactly once.
pub static Special_21: std::sync::OnceLock<Special_21_SyncCell<SpecialClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Special_21_get() -> &'static SpecialClass {
    &Special_21.get_or_init(|| unsafe { __static_init_Special_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Special_21_get_mut() -> &'static mut SpecialClass {
    let cell = Special_21.get_or_init(|| unsafe { __static_init_Special_21() });
    &mut (*(cell as *const Special_21_SyncCell<SpecialClass> as *mut Special_21_SyncCell<SpecialClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameActive_22_SyncCell<T>(T);
impl<T> std::ops::Deref for GameActive_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameActive_22_SyncCell<T> {}
unsafe impl<T> Send for GameActive_22_SyncCell<T> {}

unsafe fn __static_init_GameActive_22() -> GameActive_22_SyncCell<bool> {
    GameActive_22_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static GameActive_22: std::sync::OnceLock<GameActive_22_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameActive_22_get() -> &'static bool {
    &GameActive_22.get_or_init(|| unsafe { __static_init_GameActive_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameActive_22_get_mut() -> &'static mut bool {
    let cell = GameActive_22.get_or_init(|| unsafe { __static_init_GameActive_22() });
    &mut (*(cell as *const GameActive_22_SyncCell<bool> as *mut GameActive_22_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioInit_23_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioInit_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioInit_23_SyncCell<T> {}
unsafe impl<T> Send for ScenarioInit_23_SyncCell<T> {}

unsafe fn __static_init_ScenarioInit_23() -> ScenarioInit_23_SyncCell<i32> {
    ScenarioInit_23_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ScenarioInit_23: std::sync::OnceLock<ScenarioInit_23_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_23_get() -> &'static i32 {
    &ScenarioInit_23.get_or_init(|| unsafe { __static_init_ScenarioInit_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_23_get_mut() -> &'static mut i32 {
    let cell = ScenarioInit_23.get_or_init(|| unsafe { __static_init_ScenarioInit_23() });
    &mut (*(cell as *const ScenarioInit_23_SyncCell<i32> as *mut ScenarioInit_23_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameToPlay_24_SyncCell<T>(T);
impl<T> std::ops::Deref for GameToPlay_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameToPlay_24_SyncCell<T> {}
unsafe impl<T> Send for GameToPlay_24_SyncCell<T> {}

unsafe fn __static_init_GameToPlay_24() -> GameToPlay_24_SyncCell<GameEnum> {
    GameToPlay_24_SyncCell(unsafe {  GameEnum_GAME_NORMAL
    })
}

/// The static, initialised exactly once.
pub static GameToPlay_24: std::sync::OnceLock<GameToPlay_24_SyncCell<GameEnum>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameToPlay_24_get() -> &'static GameEnum {
    &GameToPlay_24.get_or_init(|| unsafe { __static_init_GameToPlay_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameToPlay_24_get_mut() -> &'static mut GameEnum {
    let cell = GameToPlay_24.get_or_init(|| unsafe { __static_init_GameToPlay_24() });
    &mut (*(cell as *const GameToPlay_24_SyncCell<GameEnum> as *mut GameToPlay_24_SyncCell<GameEnum>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CrateCount_25_SyncCell<T>(T);
impl<T> std::ops::Deref for CrateCount_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CrateCount_25_SyncCell<T> {}
unsafe impl<T> Send for CrateCount_25_SyncCell<T> {}

unsafe fn __static_init_CrateCount_25() -> CrateCount_25_SyncCell<i32> {
    CrateCount_25_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CrateCount_25: std::sync::OnceLock<CrateCount_25_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CrateCount_25_get() -> &'static i32 {
    &CrateCount_25.get_or_init(|| unsafe { __static_init_CrateCount_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CrateCount_25_get_mut() -> &'static mut i32 {
    let cell = CrateCount_25.get_or_init(|| unsafe { __static_init_CrateCount_25() });
    &mut (*(cell as *const CrateCount_25_SyncCell<i32> as *mut CrateCount_25_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShapeBufferSize_26_SyncCell<T>(T);
impl<T> std::ops::Deref for ShapeBufferSize_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShapeBufferSize_26_SyncCell<T> {}
unsafe impl<T> Send for ShapeBufferSize_26_SyncCell<T> {}

unsafe fn __static_init_ShapeBufferSize_26() -> ShapeBufferSize_26_SyncCell<i32> {
    ShapeBufferSize_26_SyncCell(unsafe {  65536
    })
}

/// The static, initialised exactly once.
pub static ShapeBufferSize_26: std::sync::OnceLock<ShapeBufferSize_26_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShapeBufferSize_26_get() -> &'static i32 {
    &ShapeBufferSize_26.get_or_init(|| unsafe { __static_init_ShapeBufferSize_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShapeBufferSize_26_get_mut() -> &'static mut i32 {
    let cell = ShapeBufferSize_26.get_or_init(|| unsafe { __static_init_ShapeBufferSize_26() });
    &mut (*(cell as *const ShapeBufferSize_26_SyncCell<i32> as *mut ShapeBufferSize_26_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Smudges_30_SyncCell<T>(T);
impl<T> std::ops::Deref for Smudges_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Smudges_30_SyncCell<T> {}
unsafe impl<T> Send for Smudges_30_SyncCell<T> {}

unsafe fn __static_init_Smudges_30() -> Smudges_30_SyncCell<SmudgeHeapClass> {
    Smudges_30_SyncCell(unsafe {
        {
            let mut __v: SmudgeHeapClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static Smudges_30: std::sync::OnceLock<Smudges_30_SyncCell<SmudgeHeapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Smudges_30_get() -> &'static SmudgeHeapClass {
    &Smudges_30.get_or_init(|| unsafe { __static_init_Smudges_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Smudges_30_get_mut() -> &'static mut SmudgeHeapClass {
    let cell = Smudges_30.get_or_init(|| unsafe { __static_init_Smudges_30() });
    &mut (*(cell as *const Smudges_30_SyncCell<SmudgeHeapClass> as *mut Smudges_30_SyncCell<SmudgeHeapClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Map_27_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_27_SyncCell<T> {}
unsafe impl<T> Send for Map_27_SyncCell<T> {}

unsafe fn __static_init_Map_27() -> Map_27_SyncCell<MapClass> {
    Map_27_SyncCell(unsafe {
    {
        let mut __v: MapClass = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Map_27: std::sync::OnceLock<Map_27_SyncCell<MapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_27_get() -> &'static MapClass {
    &Map_27.get_or_init(|| unsafe { __static_init_Map_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_27_get_mut() -> &'static mut MapClass {
    let cell = Map_27.get_or_init(|| unsafe { __static_init_Map_27() });
    &mut (*(cell as *const Map_27_SyncCell<MapClass> as *mut Map_27_SyncCell<MapClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SmudgePool_50_SyncCell<T>(T);
impl<T> std::ops::Deref for SmudgePool_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SmudgePool_50_SyncCell<T> {}
unsafe impl<T> Send for SmudgePool_50_SyncCell<T> {}

unsafe fn __static_init_SmudgePool_50() -> SmudgePool_50_SyncCell<[u8; 22528]> {
    SmudgePool_50_SyncCell(unsafe {  [0_u8; 22528]
    })
}

/// The static, initialised exactly once.
pub static SmudgePool_50: std::sync::OnceLock<SmudgePool_50_SyncCell<[u8; 22528]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SmudgePool_50_get() -> &'static [u8; 22528] {
    &SmudgePool_50.get_or_init(|| unsafe { __static_init_SmudgePool_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SmudgePool_50_get_mut() -> &'static mut [u8; 22528] {
    let cell = SmudgePool_50.get_or_init(|| unsafe { __static_init_SmudgePool_50() });
    &mut (*(cell as *const SmudgePool_50_SyncCell<[u8; 22528]> as *mut SmudgePool_50_SyncCell<[u8; 22528]>)).0
}
pub unsafe fn CNC_Smudge_Delete_This_33(mut object: *mut SmudgeClass) {
    if !object.is_null() {
        if *GameActive_22_get_mut() {
            ObjectClass::Limbo(&mut *(object as *mut ObjectClass));
        }
        SmudgeClass::operator_delete((object as *mut c_void));
    }
}

pub unsafe fn CNC_SmudgeCpp_Pool_Init_51() {
    (unsafe {
        SmudgeHeapClass::Set_Heap(
            &raw mut (*Smudges_30_get_mut()),
            ((*SmudgePool_50_get_mut()).as_mut_ptr()
                as *mut c_void),
            256,
            (::std::mem::size_of::<SmudgeClass>() as i32),
        )
    });
}
pub unsafe fn CNC_SmudgeCpp_Pool_Slot_52(mut index: i32) -> *mut c_void {
    if ((index) < (0)) || ((index) >= (256)) {
        return std::ptr::null_mut();
    }
    return (((*SmudgePool_50_get_mut())
        .as_mut_ptr()
        .offset(
            (((index as usize) as u64).wrapping_mul((::std::mem::size_of::<SmudgeClass>() as u64)))
                as isize,
        )) as *mut c_void);
}

pub unsafe fn __cpp2rust_init_globals() {
    *VTable_32_get();
    *ToOwn_31_get();
    *SmudgeTypeRecords_18_get();
    *OverlayTypeRecords_19_get();
    *SmudgeTypesReady_45_get();
    *SmudgeStrtokState_13_get();
    *Ground_20_get();
    *Special_21_get();
    *GameActive_22_get();
    *ScenarioInit_23_get();
    *GameToPlay_24_get();
    *CrateCount_25_get();
    *ShapeBufferSize_26_get();
    *Smudges_30_get();
    *Map_27_get();
    *SmudgePool_50_get();
}

pub unsafe fn smudge_map_mut() -> &'static mut MapClass { Map_27_get_mut() }
pub unsafe fn smudge_pool_mut() -> &'static mut SmudgeHeapClass { Smudges_30_get_mut() }
pub unsafe fn smudge_types_mut() -> &'static mut [SmudgeTypeClass; 16] { SmudgeTypeRecords_18_get_mut() }
pub unsafe fn overlay_types_mut() -> &'static mut [OverlayTypeClass; 32] { OverlayTypeRecords_19_get_mut() }
pub unsafe fn smudge_game_active_mut() -> &'static mut bool { GameActive_22_get_mut() }
pub unsafe fn smudge_scenario_init_mut() -> &'static mut i32 { ScenarioInit_23_get_mut() }
pub unsafe fn smudge_shape_buffer_size_mut() -> &'static mut i32 { ShapeBufferSize_26_get_mut() }
pub unsafe fn smudge_strtok_state_mut() -> &'static mut *mut c_char { SmudgeStrtokState_13_get_mut() }
pub unsafe fn smudge_types_ready_mut() -> &'static mut bool { SmudgeTypesReady_45_get_mut() }

