use std::ffi::{c_char, c_void};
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
pub unsafe fn operator_sub_2(mut f1: FacingType, mut f2: FacingType) -> FacingType {
    return ((((f1 as i32) - (f2 as i32)) & (7)) as FacingType);
}
pub unsafe fn operator_sub_3(mut f1: FacingType, mut f2: i32) -> FacingType {
    return ((((f1 as i32) - (f2)) & (7)) as FacingType);
}
pub unsafe fn operator_add_assign_4(f1: *mut FacingType, mut f2: FacingType) -> FacingType {
    (*f1) = (((((*f1) as i32) + (f2 as i32)) & (7)) as FacingType);
    return (*f1);
}
pub unsafe fn operator_add_assign_5(f1: *mut FacingType, mut f2: i32) -> FacingType {
    (*f1) = (((((*f1) as i32) + (f2)) & (7)) as FacingType);
    return (*f1);
}
pub unsafe fn operator_mul_6(mut f1: FacingType, mut f2: FacingType) -> i32 {
    return ((f1 as i32) * (f2 as i32));
}
pub type DirType = u32;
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
pub type MoveType = u8;
pub const MoveType_MOVE_OK: MoveType = 0;
pub const MoveType_MOVE_CLOAK: MoveType = 1;
pub const MoveType_MOVE_MOVING_BLOCK: MoveType = 2;
pub const MoveType_MOVE_DESTROYABLE: MoveType = 3;
pub const MoveType_MOVE_TEMP: MoveType = 4;
pub const MoveType_MOVE_NO: MoveType = 5;
pub const MoveType_MOVE_COUNT: MoveType = 6;
pub type HousesType = u32;
pub const HousesType_HOUSE_GOOD: HousesType = 0;
pub const HousesType_HOUSE_BAD: HousesType = 1;
pub const HousesType_HOUSE_NEUTRAL: HousesType = 2;
pub const HousesType_HOUSE_MULTI1: HousesType = 3;
pub const HousesType_HOUSE_MULTI2: HousesType = 4;
pub const HousesType_HOUSE_MULTI3: HousesType = 5;
pub const HousesType_HOUSE_MULTI4: HousesType = 6;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
pub const HousesType_HOUSE_LAST: HousesType = 6;
pub const HousesType_HOUSE_COUNT: HousesType = 7;
pub const HousesType_HOUSE_NONE: HousesType = 7;
pub const HousesType_HOUSE_RANDOM: HousesType = 8;
pub type GameType = u32;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_MODEM: GameType = 1;
pub const GameType_GAME_NULL_MODEM: GameType = 2;
pub const GameType_GAME_IPX: GameType = 3;
pub const GameType_GAME_INTERNET: GameType = 4;
pub type BenchType = u8;
pub const BenchType_BENCH_GAME_FRAME: BenchType = 0;
pub const BenchType_BENCH_FINDPATH: BenchType = 1;
pub const BenchType_BENCH_COUNT: BenchType = 2;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct PathType {
    pub Start: i16,
    pub Cost: i32,
    pub Length: i32,
    pub Command: *mut FacingType,
    pub Overlap: *mut u32,
    pub LastOverlap: i16,
    pub LastFixup: i16,
}
pub unsafe fn BStart_20(mut type_: BenchType) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_BenchBegins_8)).postfix_inc();
}
pub unsafe fn BEnd_21(mut type_: BenchType) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_BenchEnds_9)).postfix_inc();
}
pub unsafe fn Mem_Copy_22(
    mut source: *const c_void,
    mut dest: *mut c_void,
    mut bytes: u32,
) {
    {
        let mut __tmp_0 = { (bytes as usize) };
        if __tmp_0 != 0 {
            ::std::ptr::copy_nonoverlapping(source, dest, __tmp_0)
        }
        dest
    };
}
pub unsafe fn Cell_X_23(mut cell: i16) -> i32 {
    return ((cell as i32) & (63));
}
pub unsafe fn Cell_Y_24(mut cell: i16) -> i32 {
    return (((cell as i32) >> (6)) & (63));
}
pub unsafe fn Cell_Coord_25(mut cell: i16) -> u32 {
    let mut coord: u32 = (((256) / (2)) as u32);
    coord |= ((((unsafe { Cell_X_23(cell) }) & (255)) as u32) << (8));
    coord |= ((((256) / (2)) as u32) << (16));
    coord |= ((((unsafe { Cell_Y_24(cell) }) & (255)) as u32) << (24));
    return (coord);
}
pub unsafe fn Coord_Cell_26(mut coord: u32) -> i16 {
    return (((((coord) >> (8)) & (255_u32)) | ((((coord) >> (24)) & (255_u32)) << (6))) as i16);
}
pub unsafe fn Coord_X_27(mut coord: u32) -> i32 {
    return (((coord) & (65535_u32)) as i32);
}
pub unsafe fn Coord_Y_28(mut coord: u32) -> i32 {
    return ((((coord) >> (16)) & (65535_u32)) as i32);
}
pub unsafe fn Distance_29(mut coord1: u32, mut coord2: u32) -> i32 {
    let mut diff1: i32 = 0_i32;
    let mut diff2: i32 = 0_i32;
    diff1 = ((unsafe { Coord_Y_28(coord1) }) - (unsafe { Coord_Y_28(coord2) }));
    if ((diff1) < (0)) {
        diff1 = -diff1;
    }
    diff2 = ((unsafe { Coord_X_27(coord1) }) - (unsafe { Coord_X_27(coord2) }));
    if ((diff2) < (0)) {
        diff2 = -diff2;
    }
    if ((diff1) > (diff2)) {
        return (((diff1 as u32).wrapping_add(((diff2 as u32).wrapping_div(2_u32)))) as i32);
    }
    return (((diff2 as u32).wrapping_add(((diff1 as u32).wrapping_div(2_u32)))) as i32);
}
pub unsafe fn Desired_Facing8_30(mut x1: i32, mut y1: i32, mut x2: i32, mut y2: i32) -> DirType {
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
        return ((index) as DirType);
    }
    let mut adder: i32 = ((index) & (64));
    if ((xdiff as u32) == (bigger)) {
        adder ^= 64;
    }
    index += adder;
    return ((index) as DirType);
}
pub unsafe fn Direction_31(mut cell1: i16, mut cell2: i16) -> DirType {
    return (unsafe {
        let _x1: i32 = (unsafe { Cell_X_23(cell1) });
        let _y1: i32 = (unsafe { Cell_Y_24(cell1) });
        let _x2: i32 = (unsafe { Cell_X_23(cell2) });
        let _y2: i32 = (unsafe { Cell_Y_24(cell2) });
        Desired_Facing8_30(_x1, _y1, _x2, _y2)
    });
}
pub unsafe fn Dir_Facing_32(mut facing: DirType) -> FacingType {
    return (((((((facing as i32) + (16)) as u8) as i32) & (255)) >> (5)) as FacingType);
}
pub unsafe fn Adjacent_Cell_33(mut cell: i16, mut dir: FacingType) -> i16 {
    if ((dir as i32) < 0) || ((dir as i32) > 7) {
        return cell;
    }
    return (((cell as i32)
        + ((*std::cell::LazyCell::force_mut(&mut *&raw mut AdjacentCell_7))[(dir as i32) as usize]
            as i32)) as i16);
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SessionClass {
    pub Type: GameType,
}
impl Default for SessionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SessionClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MapClass {}
impl MapClass {
    pub unsafe fn Cell_Threat(this: *const Self, mut cell: i16, mut owner: HousesType) -> i32 {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_UseThreatTable_17)) {
            let mut idx: u32 = ((cell as u16) as u32);
            if ((idx) < (((64) * (64)) as u32)) {
                return ((*std::cell::LazyCell::force_mut(
                    &mut *&raw mut CNC_Findpath_ThreatTable_16,
                ))[(idx) as usize]);
            }
        }
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_DefaultThreat_18));
    }
    pub unsafe fn Flag_To_Redraw(this: *mut Self, mut redraw: bool) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_FlagRedrawCalls_35))
            .postfix_inc();
    }
    pub unsafe fn Cell_Distance(this: *const Self, mut cell1: i16, mut cell2: i16) -> i32 {
        let mut dx: i32 = ((unsafe { Cell_X_23(cell1) }) - (unsafe { Cell_X_23(cell2) }));
        let mut dy: i32 = ((unsafe { Cell_Y_24(cell1) }) - (unsafe { Cell_Y_24(cell2) }));
        if ((dx) < (0)) {
            dx = -dx;
        }
        if ((dy) < (0)) {
            dy = -dy;
        }
        return ((dx) + (dy));
    }
    pub unsafe fn Coord_To_Pixel(
        this: *const Self,
        mut coord: u32,
        x: *mut i32,
        y: *mut i32,
    ) -> bool {
        (*x) = ((unsafe { Coord_X_27(coord) }) / (2));
        (*y) = ((unsafe { Coord_Y_28(coord) }) / (2));
        return (true);
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TeamTypeClass {
    pub IsRoundAbout: bool,
}
impl Default for TeamTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TeamClass {
    pub Class: *mut TeamTypeClass,
    pub Risk: i32,
}
impl Default for TeamClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub type anon_37 = u32;
pub const anon_37_TBLACK: anon_37 = 0;
pub const anon_37_PURPLE: anon_37 = 1;
pub const anon_37_CYAN: anon_37 = 2;
pub const anon_37_GREEN: anon_37 = 3;
pub const anon_37_LTGREEN: anon_37 = 4;
pub const anon_37_YELLOW: anon_37 = 5;
pub const anon_37_PINK: anon_37 = 6;
pub const anon_37_BROWN: anon_37 = 7;
pub const anon_37_RED: anon_37 = 8;
pub const anon_37_LTCYAN: anon_37 = 9;
pub const anon_37_LTBLUE: anon_37 = 10;
pub const anon_37_BLUE: anon_37 = 11;
pub const anon_37_BLACK: anon_37 = 12;
pub const anon_37_GREY: anon_37 = 13;
pub const anon_37_LTGREY: anon_37 = 14;
pub const anon_37_WHITE: anon_37 = 15;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SpecialClass {
    pub IsShowPath: bool,
}
impl Default for SpecialClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SpecialClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GraphicViewPortClass {
    pub Width: i32,
    pub Height: i32,
}
impl GraphicViewPortClass {
    pub unsafe fn Put_Pixel(this: *mut Self, mut x: i32, mut y: i32, mut color: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_PutPixelCalls_40))
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_LastPutPixelX_41)) = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_LastPutPixelY_42)) = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_LastPutPixelColor_43)) = color;
    }
    pub unsafe fn Clear(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_ClearCalls_44)).postfix_inc();
    }
}
impl Default for GraphicViewPortClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicViewPortClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub unsafe fn Set_Logic_Page_56(mut page: *mut GraphicViewPortClass) -> *mut GraphicViewPortClass {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_SetLogicPageCalls_50))
        .postfix_inc();
    let mut old: *mut GraphicViewPortClass =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPagePtr_55));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPagePtr_55)) = page;
    return (old);
}
pub unsafe fn Set_Logic_Page_57(page: *mut GraphicViewPortClass) -> *mut GraphicViewPortClass {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_SetLogicPageCalls_50))
        .postfix_inc();
    let mut old: *mut GraphicViewPortClass =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPagePtr_55));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPagePtr_55)) = (page);
    return (old);
}
pub unsafe fn Fat_Put_Pixel_58(
    mut x: i32,
    mut y: i32,
    mut color: i32,
    mut size: i32,
    page: *mut GraphicViewPortClass,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_FatPutPixelCalls_45))
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_LastFatColor_46)) = color;
}
pub unsafe fn Fancy_Text_Print_59(
    mut text: *const c_char,
    mut x: i32,
    mut y: i32,
    mut color: i32,
    mut bgcolor: i32,
    mut flags: i32,
    __args: Box<[VaArg]>,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_FancyCalls_47)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_LastFancyFlags_48)) = flags;
}
pub unsafe fn Get_Key_Num_60() -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_GetKeyNumCalls_49)).postfix_inc();
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_KeyNumValue_39));
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FootClass {
    pub Coord: u32,
    pub Team: *mut TeamClass,
    pub Special: SpecialClass,
}
impl FootClass {
pub unsafe fn Distance(this: *const Self, mut coord: u32) -> i32 {
        return (unsafe { Distance_29((*this).Coord, coord) });
    }
pub unsafe fn Is_Selected_By_Player(this: *const Self) -> bool {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_SelectedValue_19))
            != (0));
    }
pub unsafe fn Risk(this: *const Self) -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_RiskValue_14));
    }
pub unsafe fn Owner(this: *const Self) -> HousesType {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_OwnerValue_15));
    }
pub unsafe fn Can_Enter_Cell(
        this: *const Self,
        mut cell: i16,
        mut from: FacingType,
    ) -> MoveType {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_UseCanEnterTable_12)) {
            let mut idx: u32 = ((cell as u16) as u32);
            if ((idx) < (((64) * (64)) as u32)) {
                return ((*std::cell::LazyCell::force_mut(
                    &mut *&raw mut CNC_Findpath_CanEnterTable_11,
                ))[(idx) as usize]);
            }
        }
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_DefaultMove_13));
    }
pub unsafe fn Unravel_Loop(
        this: *mut Self,
        mut path: *mut PathType,
        mut cell: *mut i16,
        mut dir: *mut FacingType,
        mut sx: i32,
        mut sy: i32,
        mut dx: i32,
        mut dy: i32,
        mut threshhold: MoveType,
    ) -> bool {
        let mut curr_dir: FacingType = (*dir);
        let mut curr_pos: i16 =
            (unsafe { Adjacent_Cell_33((*cell), (unsafe { Opposite_62(curr_dir) })) });
        let mut idx: i32 = (*path).Length;
        let mut list: *mut FacingType =
            (&mut (*(*path).Command.offset(((idx) - (1)) as isize)) as *mut FacingType);
        let mut checkx: i32 = 0_i32;
        let mut checky: i32 = 0_i32;
        let mut last_was_line: i32 = (false as i32);
        'loop_: while (idx != 0) {
            checkx = (unsafe { Cell_X_23(curr_pos) });
            checky = (unsafe { Cell_Y_24(curr_pos) });
            if (!((unsafe { Point_Relative_To_Line_70(checkx, checky, sx, sy, dx, dy) }) != 0))
                || (last_was_line != 0)
            {
                if (((curr_dir as i32) & (1)) != 0)
                    && ((curr_pos as i32) != ((*path).LastFixup as i32))
                {
                    (*cell) = curr_pos;
                    (*dir) = (*(list.offset(-((1) as isize))));
                    (*path).Length = idx;
                    (*path).LastFixup = curr_pos;
                    (unsafe { Draw_Cell_Point_63(curr_pos, true, -1_i32, (anon_37_CYAN as i32)) });
                    return (true);
                }
                last_was_line = (!(last_was_line != 0) as i32);
            }
            (*path).Cost -=
                (unsafe { FootClass::Passable_Cell(this, curr_pos, (*list), -1_i32, threshhold) });
            (*(*path).Overlap.offset(((curr_pos as i32) >> (5)) as isize)) &=
                (!((1) << (((curr_pos as i32) & (31)) - (1))) as u32);
            (unsafe { Draw_Cell_Point_63(curr_pos, true, -1_i32, (anon_37_LTCYAN as i32)) });
            curr_dir = (*list.postfix_dec());
            curr_pos = (unsafe { Adjacent_Cell_33(curr_pos, (unsafe { Opposite_62(curr_dir) })) });
            idx.postfix_dec();
        }
        return (false);
    }
pub unsafe fn Register_Cell(
        this: *mut Self,
        mut path: *mut PathType,
        mut cell: i16,
        mut dir: FacingType,
        mut cost: i32,
        mut threshhold: MoveType,
    ) -> bool {
        let mut list: *mut FacingType = std::ptr::null_mut();
        let mut pos: i32 = ((cell as i32) >> (5));
        let mut bit: i32 = (((cell as i32) & (31)) - (1));
        if (((*(*path).Overlap.offset((pos) as isize)) & (((1) << (bit)) as u32)) != 0) {
            if (((*(*path).Command.offset((((*path).Length) - (1)) as isize)) as i32)
                == ((unsafe { Opposite_62(dir) }) as i32))
            {
                let mut pos: i16 =
                    (unsafe { Adjacent_Cell_33(cell, (unsafe { Opposite_62(dir) })) });
                (*(*path).Overlap.offset(((pos as i32) >> (5)) as isize)) &=
                    (!((1) << (((pos as i32) & (31)) - (1))) as u32);
                (*path).Length.postfix_dec();
                (unsafe { Draw_Cell_Point_63(pos, true, -1_i32, (anon_37_BLUE as i32)) });
            } else {
                if (((*path).LastOverlap as i32) == (cell as i32)) {
                    return (false);
                } else {
                    (*path).LastOverlap = cell;
                }
                let mut pos: i16 = (*path).Start;
                let mut newlen: i32 = 0;
                let mut idx: i32 = 0;
                list = (*path).Command;
                if ((pos as i32) != (cell as i32)) {
                    'loop_: while ((idx) < ((*path).Length)) {
                        pos = (unsafe { Adjacent_Cell_33(pos, (*list)) });
                        if ((pos as i32) == (cell as i32)) {
                            idx.postfix_inc();
                            list.postfix_inc();
                            break;
                        }
                        idx.postfix_inc();
                        list.postfix_inc();
                    }
                    newlen = idx;
                }
                'loop_: while ((idx) < ((*path).Length)) {
                    pos = (unsafe { Adjacent_Cell_33(pos, (*list)) });
                    (*path).Cost -= (unsafe {
                        FootClass::Passable_Cell(this, pos, (*list), -1_i32, threshhold)
                    });
                    (*(*path).Overlap.offset(((pos as i32) >> (5)) as isize)) &=
                        (!((1) << (((pos as i32) & (31)) - (1))) as u32);
                    (unsafe { Draw_Cell_Point_63(pos, true, -1_i32, (anon_37_LTBLUE as i32)) });
                    idx.postfix_inc();
                    list.postfix_inc();
                }
                (*path).Length = newlen;
            }
        } else {
            let mut cpos: i32 = (*path).Length.postfix_inc();
            (*(*path).Command.offset((cpos) as isize)) = dir;
            (*path).Cost += cost;
            (*(*path).Overlap.offset((pos) as isize)) |= (((1) << (bit)) as u32);
        }
        return (true);
    }
pub unsafe fn Find_Path(
        this: *mut Self,
        mut dest: i16,
        mut final_moves: *mut FacingType,
        mut maxlen: i32,
        mut threshhold: MoveType,
    ) -> *mut PathType {
        let mut source: i16 = 0_i16;
        let mut next: i16 = 0_i16;
        let mut startcell: i16 = 0_i16;
        let mut direction: FacingType = (0 as c_char);
        let mut newdir: FacingType = (0 as c_char);
        let mut left: bool = false;
        let mut right: bool = false;
        let mut len: i32 = 0_i32;
        let mut unit_threat: i32 = 0_i32;
        let mut cost: i32 = 0_i32;
        let mut moves_left: [FacingType; 302] = [(0 as c_char); 302];
        let mut moves_right: [FacingType; 302] = [(0 as c_char); 302];
        let mut pleft: PathType = <PathType>::default();
        let mut pright: PathType = <PathType>::default();
        let mut which: *mut PathType = std::ptr::null_mut();
        let mut threat: i32 = 0_i32;
        let mut threat_stage: i32 = 0_i32;
        crate::goto_block!({
            '__entry: {
                source = (unsafe { Coord_Cell_26((*this).Coord) });
                left = false;
                right = false;
                pleft = <PathType>::default();
                pright = <PathType>::default();
                threat = 0;
                threat_stage = 0;
                if !(!(final_moves).is_null()) {
                    return std::ptr::null_mut();
                }
                if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Find_Path_38)) {
                    (*DrawPath_61_get_mut()) =
                        (unsafe { FootClass::Is_Selected_By_Player((this).cast_const()) })
                            && ((*this).Special.IsShowPath);
                } else {
                    (*DrawPath_61_get_mut()) =
                        (unsafe { FootClass::Is_Selected_By_Player((this).cast_const()) });
                }
                (unsafe {
                    FootClass::Debug_Draw_Map(
                        this,
                        (c"Initial Draw".as_ptr()).cast_mut(),
                        source,
                        dest,
                        false,
                    )
                });
                if (!((*this).Team).is_null()) && ((*(*(*this).Team).Class).IsRoundAbout) {
                    unit_threat = if !((*this).Team).is_null() {
                        (*(*this).Team).Risk
                    } else {
                        (unsafe { FootClass::Risk((this).cast_const()) })
                    };
                    threat_stage = 0;
                    threat = 0;
                } else {
                    unit_threat = {
                        threat = -1_i32;
                        threat
                    };
                }
                (*StartLocation_69_get_mut()) = source;
                (*DestLocation_68_get_mut()) = dest;
                (*path_71_get_mut()).Start = source;
                (*path_71_get_mut()).Cost = 0;
                (*path_71_get_mut()).Length = 0;
                (*path_71_get_mut()).Command = final_moves;
                (*(*path_71_get_mut())
                    .Command
                    .offset((0) as isize)) = FacingType_FACING_NONE;
                (*path_71_get_mut()).Overlap =
                    (*MainOverlap_65_get_mut()).as_mut_ptr();
                (*path_71_get_mut()).LastOverlap =
                    (-1_i32 as i16);
                (*path_71_get_mut()).LastFixup =
                    (-1_i32 as i16);
                {
                    let mut __tmp_1 = {
                        ((*path_71_get_mut()).Overlap
                            as *mut c_void)
                    };
                    let mut byte_0 = __tmp_1 as *mut u8;
                    for offset in 0..::std::mem::size_of::<[u32; 128]>() {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    __tmp_1
                };
                (*(*path_71_get_mut())
                    .Overlap
                    .offset(((source as i32) >> (5)) as isize)) |=
                    (((1) << (((source as i32) & (31)) - (1))) as u32);
                startcell = source;
                maxlen.postfix_dec();
                'findpath_outer: while (((*path_71_get_mut()).Length)
                    < (maxlen))
                {
                    crate::goto_block!({
                        '__entry_2: {}
                        'top_of_list: loop {
                            if ((startcell as i32) == (dest as i32)) {
                                break 'findpath_outer;
                            }
                            direction = (unsafe {
                                Dir_Facing_32((unsafe { Direction_31((startcell), (dest)) }))
                            });
                            next = (unsafe { Adjacent_Cell_33(startcell, direction) });
                            cost = (unsafe {
                                FootClass::Passable_Cell(this, next, direction, threat, threshhold)
                            });
                            if (cost != 0) {
                                (unsafe { Draw_Cell_Point_63(next, true, threat_stage, 0) });
                                (unsafe {
                                    FootClass::Register_Cell(
                                        this,
                                        (&raw mut (*path_71_get_mut())
                                            as *mut PathType),
                                        next,
                                        direction,
                                        cost,
                                        threshhold,
                                    )
                                });
                            } else {
                                if (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Debug_Find_Path_38,
                                )) && (*DrawPath_61_get_mut()) {
                                    (unsafe {
                                        FootClass::Debug_Draw_Map(
                                            this,
                                            (c"Walk Through Obstacle".as_ptr()).cast_mut(),
                                            startcell,
                                            dest,
                                            true,
                                        )
                                    });
                                }
                                (unsafe { Draw_Cell_Point_63(next, false, threat_stage, 0) });
                                if ((next as i32) == (dest as i32)) {
                                    break 'findpath_outer;
                                }
                                {
                                    let mut limiter: i32 = 0;
                                    'loop__2: while ((limiter) < (5)) {
                                        'for_body: {
                                            'loop__3: while true {
                                                newdir = (unsafe {
                                                    Dir_Facing_32(
                                                        (unsafe { Direction_31((next), (dest)) }),
                                                    )
                                                });
                                                next = (unsafe { Adjacent_Cell_33(next, newdir) });
                                                if ((unsafe {
                                                    FootClass::Passable_Cell(
                                                        this,
                                                        next,
                                                        FacingType_FACING_NONE,
                                                        threat,
                                                        threshhold,
                                                    )
                                                }) != 0)
                                                    || ((next as i32) == (dest as i32))
                                                {
                                                    (unsafe {
                                                        Draw_Cell_Point_63(
                                                            next,
                                                            true,
                                                            threat_stage,
                                                            0,
                                                        )
                                                    });
                                                    break;
                                                } else {
                                                    (unsafe {
                                                        Draw_Cell_Point_63(
                                                            next,
                                                            false,
                                                            threat_stage,
                                                            0,
                                                        )
                                                    });
                                                }
                                                if ((next as i32) == (dest as i32)) {
                                                    if ((threat) != (-1_i32)) {
                                                        'switch: {
                                                            match { threat_stage.postfix_inc() } {
                                                                __v if __v == 0 => {
                                                                    threat = ((unit_threat) >> (1));
                                                                    break 'switch;
                                                                }
                                                                __v if __v == 1 => {
                                                                    threat += unit_threat;
                                                                    break 'switch;
                                                                }
                                                                __v if __v == 2 => {
                                                                    threat = -1_i32;
                                                                    break 'switch;
                                                                }
                                                                _ => {}
                                                            }
                                                        };
                                                        crate::goto!('top_of_list);
                                                    }
                                                    break 'findpath_outer;
                                                };
                                            }
                                            let mut follow_len: i32 =
                                                ((maxlen) + ((maxlen) >> (1)));
                                            (unsafe {
                                                FootClass::Debug_Draw_Map(
                                                    this,
                                                    (c"Follow left edge".as_ptr()).cast_mut(),
                                                    startcell,
                                                    next,
                                                    true,
                                                )
                                            });
                                            (unsafe {
                                                Mem_Copy_22(
                                                    ((&raw mut (*path_71_get_mut())
                                                        as *mut PathType)
                                                        as *const c_void),
                                                    ((&mut pleft as *mut PathType)
                                                        as *mut c_void),
                                                    (::std::mem::size_of::<PathType>() as u32),
                                                )
                                            });
                                            pleft.Command =
                                                (&mut moves_left[(0) as usize] as *mut FacingType);
                                            pleft.Overlap = (*LeftOverlap_66_get_mut())
                                            .as_mut_ptr();
                                            (unsafe {
                                                let _source: *const c_void =
                                                    ((*path_71_get_mut())
                                                    .Command
                                                        as *const c_void);
                                                let _dest: *mut c_void =
                                                    (pleft.Command as *mut c_void);
                                                let _bytes: u32 = ((*path_71_get_mut())
                                                .Length
                                                    as u32);
                                                Mem_Copy_22(_source, _dest, _bytes)
                                            });
                                            (unsafe {
                                                let _source: *const c_void =
                                                    ((*path_71_get_mut())
                                                    .Overlap
                                                        as *const c_void);
                                                let _dest: *mut c_void =
                                                    (pleft.Overlap as *mut c_void);
                                                Mem_Copy_22(
                                                    _source,
                                                    _dest,
                                                    (::std::mem::size_of::<[u32; 128]>() as u32),
                                                )
                                            });
                                            left = (unsafe {
                                                FootClass::Follow_Edge(
                                                    this,
                                                    startcell,
                                                    next,
                                                    (&mut pleft as *mut PathType),
                                                    ((-1_i32) as FacingType),
                                                    direction,
                                                    threat,
                                                    threat_stage,
                                                    300,
                                                    threshhold,
                                                )
                                            });
                                            if left {
                                                follow_len = (if ((maxlen)
                                                    < ((pleft.Length) + ((pleft.Length) >> (1))))
                                                {
                                                    (maxlen)
                                                } else {
                                                    ((pleft.Length) + ((pleft.Length) >> (1)))
                                                });
                                            }
                                            if (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Debug_Find_Path_38,
                                            )) && (*DrawPath_61_get_mut()) {
                                                (unsafe {
                                                    Fancy_Text_Print_59(
                                                        c"   Left".as_ptr(),
                                                        0,
                                                        92,
                                                        (anon_37_WHITE as i32),
                                                        (anon_37_BLACK as i32),
                                                        1,
                                                        Box::new([]),
                                                    )
                                                });
                                                (unsafe {
                                                    Fancy_Text_Print_59(
                                                        c"Total Steps".as_ptr(),
                                                        0,
                                                        100,
                                                        (anon_37_WHITE as i32),
                                                        (anon_37_BLACK as i32),
                                                        1,
                                                        Box::new([]),
                                                    )
                                                });
                                                if left {
                                                    (unsafe {
                                                        Fancy_Text_Print_59(
                                                            c"    %d".as_ptr(),
                                                            0,
                                                            108,
                                                            (anon_37_WHITE as i32),
                                                            (anon_37_BLACK as i32),
                                                            1,
                                                            Box::new([(pleft.Length).into()]),
                                                        )
                                                    });
                                                } else {
                                                    (unsafe {
                                                        Fancy_Text_Print_59(
                                                            c"   FAIL".as_ptr(),
                                                            0,
                                                            108,
                                                            (anon_37_WHITE as i32),
                                                            (anon_37_BLACK as i32),
                                                            1,
                                                            Box::new([]),
                                                        )
                                                    });
                                                }
                                            }
                                            (unsafe {
                                                FootClass::Debug_Draw_Map(
                                                    this,
                                                    (c"Follow right edge".as_ptr()).cast_mut(),
                                                    startcell,
                                                    next,
                                                    true,
                                                )
                                            });
                                            (unsafe {
                                                Mem_Copy_22(
                                                    ((&raw mut (*path_71_get_mut())
                                                        as *mut PathType)
                                                        as *const c_void),
                                                    ((&mut pright as *mut PathType)
                                                        as *mut c_void),
                                                    (::std::mem::size_of::<PathType>() as u32),
                                                )
                                            });
                                            pright.Command =
                                                (&mut moves_right[(0) as usize] as *mut FacingType);
                                            pright.Overlap = (*RightOverlap_67_get_mut())
                                            .as_mut_ptr();
                                            (unsafe {
                                                let _source: *const c_void =
                                                    ((*path_71_get_mut())
                                                    .Command
                                                        as *const c_void);
                                                let _dest: *mut c_void =
                                                    (pright.Command as *mut c_void);
                                                let _bytes: u32 = ((*path_71_get_mut())
                                                .Length
                                                    as u32);
                                                Mem_Copy_22(_source, _dest, _bytes)
                                            });
                                            (unsafe {
                                                let _source: *const c_void =
                                                    ((*path_71_get_mut())
                                                    .Overlap
                                                        as *const c_void);
                                                let _dest: *mut c_void =
                                                    (pright.Overlap as *mut c_void);
                                                Mem_Copy_22(
                                                    _source,
                                                    _dest,
                                                    (::std::mem::size_of::<[u32; 128]>() as u32),
                                                )
                                            });
                                            right = (unsafe {
                                                FootClass::Follow_Edge(
                                                    this,
                                                    startcell,
                                                    next,
                                                    (&mut pright as *mut PathType),
                                                    ((1) as FacingType),
                                                    direction,
                                                    threat,
                                                    threat_stage,
                                                    300,
                                                    threshhold,
                                                )
                                            });
                                            if (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Debug_Find_Path_38,
                                            )) && (*DrawPath_61_get_mut()) {
                                                (unsafe {
                                                    Fancy_Text_Print_59(
                                                        c"  Right".as_ptr(),
                                                        0,
                                                        92,
                                                        (anon_37_WHITE as i32),
                                                        (anon_37_BLACK as i32),
                                                        1,
                                                        Box::new([]),
                                                    )
                                                });
                                                (unsafe {
                                                    Fancy_Text_Print_59(
                                                        c"Total Steps".as_ptr(),
                                                        0,
                                                        100,
                                                        (anon_37_WHITE as i32),
                                                        (anon_37_BLACK as i32),
                                                        1,
                                                        Box::new([]),
                                                    )
                                                });
                                                if right {
                                                    (unsafe {
                                                        Fancy_Text_Print_59(
                                                            c"    %d".as_ptr(),
                                                            0,
                                                            108,
                                                            (anon_37_WHITE as i32),
                                                            (anon_37_BLACK as i32),
                                                            1,
                                                            Box::new([(pright.Length).into()]),
                                                        )
                                                    });
                                                } else {
                                                    (unsafe {
                                                        Fancy_Text_Print_59(
                                                            c"   FAIL".as_ptr(),
                                                            0,
                                                            108,
                                                            (anon_37_WHITE as i32),
                                                            (anon_37_BLACK as i32),
                                                            1,
                                                            Box::new([]),
                                                        )
                                                    });
                                                }
                                            }
                                            if (left) || (right) {
                                                break 'loop__2;
                                            }
                                            let mut __do_while = true;
                                            'loop__4: while __do_while
                                                || ((unsafe {
                                                    FootClass::Passable_Cell(
                                                        this, next, newdir, threat, threshhold,
                                                    )
                                                }) != 0)
                                            {
                                                __do_while = false;
                                                if ((next as i32) == (dest as i32)) {
                                                    if ((threat) != (-1_i32)) {
                                                        'switch: {
                                                            match { threat_stage.postfix_inc() } {
                                                                __v if __v == 0 => {
                                                                    threat = ((unit_threat) >> (1));
                                                                    break 'switch;
                                                                }
                                                                __v if __v == 1 => {
                                                                    threat += unit_threat;
                                                                    break 'switch;
                                                                }
                                                                __v if __v == 2 => {
                                                                    threat = -1_i32;
                                                                    break 'switch;
                                                                }
                                                                _ => {}
                                                            }
                                                        };
                                                        crate::goto!('top_of_list);
                                                    }
                                                    break 'findpath_outer;
                                                }
                                                newdir = (unsafe {
                                                    Dir_Facing_32(
                                                        (unsafe { Direction_31((next), (dest)) }),
                                                    )
                                                });
                                                next = (unsafe { Adjacent_Cell_33(next, newdir) });
                                            }
                                        }
                                        limiter.postfix_inc();
                                    }
                                }
                                if (!(left)) && (!(right)) {
                                    break 'findpath_outer;
                                }
                                which = (&mut pleft as *mut PathType);
                                if right {
                                    which = (&mut pright as *mut PathType);
                                    if left {
                                        if ((pleft.Length) < (pright.Length)) {
                                            which = (&mut pleft as *mut PathType);
                                        } else {
                                            which = (&mut pright as *mut PathType);
                                        }
                                    }
                                }
                                len = (*which).Length;
                                len = (if ((len) < (maxlen)) { (len) } else { (maxlen) });
                                if ((len) > (0)) {
                                    {
                                        let mut __tmp_2 = {
                                            ((&mut (*(*path_71_get_mut())
                                            .Overlap
                                            .offset((0) as isize))
                                                as *mut u32)
                                                as *mut c_void)
                                        };
                                        let mut __tmp_3 = {
                                            ((&mut (*(*which).Overlap.offset((0) as isize))
                                                as *mut u32)
                                                as *const c_void)
                                        };
                                        if ::std::mem::size_of::<[u32; 128]>() != 0 {
                                            ::std::ptr::copy_nonoverlapping(
                                                __tmp_3,
                                                __tmp_2,
                                                ::std::mem::size_of::<[u32; 128]>(),
                                            )
                                        }
                                        __tmp_2
                                    };
                                    {
                                        let mut __tmp_4 = {
                                            ((&mut (*(*path_71_get_mut())
                                            .Command
                                            .offset((0) as isize))
                                                as *mut FacingType)
                                                as *mut c_void)
                                        };
                                        let mut __tmp_5 = {
                                            ((&mut (*(*which).Command.offset((0) as isize))
                                                as *mut FacingType)
                                                as *const c_void)
                                        };
                                        let mut __tmp_6 = { (len as usize) };
                                        if __tmp_6 != 0 {
                                            ::std::ptr::copy_nonoverlapping(
                                                __tmp_5, __tmp_4, __tmp_6,
                                            )
                                        }
                                        __tmp_4
                                    };
                                    (*path_71_get_mut())
                                        .Length = len;
                                    (*path_71_get_mut())
                                        .Cost = (*which).Cost;
                                    (*path_71_get_mut())
                                        .LastOverlap = (-1_i32 as i16);
                                    (*path_71_get_mut())
                                        .LastFixup = (-1_i32 as i16);
                                } else {
                                    break 'findpath_outer;
                                }
                                (unsafe {
                                    FootClass::Debug_Draw_Map(
                                        this,
                                        (c"Walking to next obstacle".as_ptr()).cast_mut(),
                                        next,
                                        dest,
                                        true,
                                    )
                                });
                            }
                            startcell = next;
                            if (((*path_71_get_mut()).Length) >= (maxlen)) { break; }
                        }
                    });
                }
            }
            'end_of_list: loop {
                if (((*path_71_get_mut()).Length) < (maxlen)) {
                    (*(*path_71_get_mut())
                        .Command
                        .offset(
                            ((*path_71_get_mut())
                                .Length
                                .postfix_inc()) as isize,
                        )) = FacingType_FACING_NONE;
                }
                if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Find_Path_38))
                    && (*DrawPath_61_get_mut())
                {
                    (unsafe {
                        MapClass::Flag_To_Redraw(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_36)),
                            true,
                        )
                    });
                }
                (unsafe {
                    FootClass::Optimize_Moves(
                        this,
                        (&raw mut (*path_71_get_mut())
                            as *mut PathType),
                        threshhold,
                    )
                });
                if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Find_Path_38))
                    && (*DrawPath_61_get_mut())
                {
                    (unsafe {
                        FootClass::Debug_Draw_Map(
                            this,
                            (c"Final Generated Path".as_ptr()).cast_mut(),
                            startcell,
                            dest,
                            false,
                        )
                    });
                    (unsafe {
                        FootClass::Debug_Draw_Path(
                            this,
                            (&raw mut (*path_71_get_mut())
                                as *mut PathType),
                        )
                    });
                    (unsafe { Get_Key_Num_60() });
                }
                return (&raw mut (*path_71_get_mut())
                    as *mut PathType);
            }
        });
        panic!("ub: non-void function does not return a value")
    }
pub unsafe fn Follow_Edge(
        this: *mut Self,
        mut start: i16,
        mut target: i16,
        mut path: *mut PathType,
        mut search: FacingType,
        mut olddir: FacingType,
        mut threat: i32,
        mut threat_stage: i32,
        mut max_cells: i32,
        mut threshhold: MoveType,
    ) -> bool {
        let mut newdir: FacingType = (0 as c_char);
        let mut oldcell: i16 = 0_i16;
        let mut newcell: i16 = 0_i16;
        let mut cost: i32 = 0_i32;
        let mut startx: i32 = 0_i32;
        let mut starty: i32 = 0_i32;
        let mut online: i32 = (true as i32);
        let mut targetx: i32 = 0_i32;
        let mut targety: i32 = 0_i32;
        let mut oldval: i32 = 0;
        let mut cellcount: i32 = 0;
        let mut forceout: i32 = (false as i32);
        let mut firstdir: FacingType = ((-1_i32) as FacingType);
        let mut firstcell: i16 = (-1_i32 as i16);
        let mut stepped_off_line: bool = false;
        startx = (unsafe { Cell_X_23(start) });
        starty = (unsafe { Cell_Y_24(start) });
        targetx = (unsafe { Cell_X_23(target) });
        targety = (unsafe { Cell_Y_24(target) });
        if !(!(path).is_null()) {
            return (false);
        }
        (*path).LastOverlap = (-1_i32 as i16);
        (*path).LastFixup = (-1_i32 as i16);
        newdir = (unsafe { Next_Direction_64(olddir, search) });
        oldcell = start;
        newcell = (unsafe { Adjacent_Cell_33(oldcell, newdir) });
        'loop_: while (((*path).Length) < (max_cells)) {
            newdir = olddir;
            'loop__5: while true {
                let mut forcefail: bool = false;
                forcefail = false;
                newdir = (unsafe { Next_Direction_64(newdir, search) });
                if (((newdir as i32) & (FacingType_FACING_NE as i32)) != 0) {
                    let mut checkcell: i16 = 0_i16;
                    checkcell = (unsafe {
                        Adjacent_Cell_33(oldcell, (unsafe { Next_Direction_64(newdir, search) }))
                    });
                    if ((checkcell as i32) == (target as i32)) {
                        cost = (unsafe {
                            FootClass::Passable_Cell(
                                this,
                                checkcell,
                                (unsafe { Next_Direction_64(newdir, search) }),
                                threat,
                                threshhold,
                            )
                        });
                        if (cost != 0) {
                            (unsafe { Draw_Cell_Point_63(checkcell, true, threat_stage, 0) });
                            newdir = (unsafe { Next_Direction_64(newdir, search) });
                            newcell = (unsafe { Adjacent_Cell_33(oldcell, newdir) });
                            break;
                        } else {
                            (unsafe { Draw_Cell_Point_63(checkcell, false, threat_stage, 0) });
                        }
                    }
                    checkcell = (unsafe { Adjacent_Cell_33(oldcell, newdir) });
                    let mut checkx: i32 = (unsafe { Cell_X_23(checkcell) });
                    let mut checky: i32 = (unsafe { Cell_Y_24(checkcell) });
                    let mut checkval: i32 = (unsafe {
                        Point_Relative_To_Line_70(checkx, checky, startx, starty, targetx, targety)
                    });
                    if (checkval != 0) && (!(online != 0)) {
                        forcefail = (((checkval) ^ (oldval)) < (0));
                    } else {
                        forcefail = false;
                    }
                    if ((forcefail) && (((*path).Length) > (0)))
                        && (((((newdir as i32) ^ (4)) as FacingType) as i32)
                            == ((*(*path).Command.offset((((*path).Length) - (1)) as isize))
                                as i32))
                    {
                        forcefail = false;
                    }
                }
                if ((newdir as i32) == (olddir as i32)) {
                    return (false);
                }
                newcell = (unsafe { Adjacent_Cell_33(oldcell, newdir) });
                if (!(forcefail))
                    && (({
                        cost = (unsafe {
                            FootClass::Passable_Cell(this, newcell, newdir, threat, threshhold)
                        });
                        cost
                    }) != (0))
                {
                    (unsafe { Draw_Cell_Point_63(newcell, true, threat_stage, 0) });
                    break;
                } else {
                    (unsafe {
                        Draw_Cell_Point_63(
                            newcell,
                            false,
                            threat_stage,
                            if (forcefail) {
                                (anon_37_BROWN as i32)
                            } else {
                                0
                            },
                        )
                    });
                    if ((newcell as i32) == (target as i32)) {
                        forceout = (true as i32);
                        break;
                    }
                };
            }
            if !(forceout != 0) {
                if !(unsafe {
                    FootClass::Register_Cell(this, path, newcell, newdir, cost, threshhold)
                }) {
                    if !(unsafe {
                        FootClass::Unravel_Loop(
                            this,
                            path,
                            &mut newcell,
                            &mut newdir,
                            startx,
                            starty,
                            targetx,
                            targety,
                            threshhold,
                        )
                    }) {
                        return (false);
                    }
                    newdir = (unsafe {
                        Next_Direction_64(newdir, (((search as i32) * (2)) as FacingType))
                    });
                }
                let mut newx: i32 = (unsafe { Cell_X_23(newcell) });
                let mut newy: i32 = (unsafe { Cell_Y_24(newcell) });
                let mut val: i32 = (unsafe {
                    Point_Relative_To_Line_70(newx, newy, startx, starty, targetx, targety)
                });
                if (val != 0) {
                    oldval = val;
                    online = (false as i32);
                } else {
                    online = (true as i32);
                }
                cellcount.postfix_inc();
                if ((cellcount) == (400)) {
                    return (false);
                }
            }
            if ((newcell as i32) == (target as i32)) {
                (*(*path).Command.offset(((*path).Length) as isize)) = FacingType_FACING_NONE;
                return (true);
            }
            if ((newcell as i32) == (firstcell as i32)) && ((newdir as i32) == (firstdir as i32)) {
                return (false);
            }
            if ((firstcell as i32) == (-1_i32)) {
                firstcell = newcell;
                firstdir = newdir;
            }
            olddir =
                (unsafe { Next_Direction_64(newdir, (((-(search as i32)) * (3)) as FacingType)) });
            oldcell = newcell;
        }
        return (false);
    }
pub unsafe fn Optimize_Moves(
        this: *mut Self,
        mut path: *mut PathType,
        mut threshhold: MoveType,
    ) -> i32 {
        let mut cmd1: *mut FacingType = std::ptr::null_mut();
        let mut cmd2: *mut FacingType = std::ptr::null_mut();
        let mut newcmd: FacingType = (0 as c_char);
        let mut newdir: FacingType = (0 as c_char);
        let mut cell: i16 = 0_i16;
        if (!(!(path).is_null())) || (!(!((*path).Command).is_null())) {
            return (0);
        }
        (*(*path).Command.offset(((*path).Length) as isize)) = FacingType_FACING_NONE;
        cell = (*path).Start;
        if (((*path).Length) > (1)) {
            cmd2 = (*path).Command.offset((1) as isize);
            'loop_: while (((*cmd2) as i32) != (FacingType_FACING_NONE as i32)) {
                cmd1 = cmd2.offset(-((1) as isize));
                'loop__6: while (((*cmd1) as i32) == (((-2_i32) as FacingType) as i32))
                    && ((cmd1) != ((*path).Command))
                {
                    cmd1.postfix_dec();
                }
                if (((*cmd1) as i32) == (((-2_i32) as FacingType) as i32)) {
                    cmd2.postfix_inc();
                    continue 'loop_;
                }
                newcmd = (unsafe {
                    let _f1: FacingType = (*cmd2);
                    operator_sub_2(_f1, (*cmd1))
                });
                if ((newcmd as i32) < (FacingType_FACING_N as i32)) {
                    newcmd = (unsafe {
                        let _f1: FacingType = newcmd;
                        operator_add_0(_f1, FacingType_FACING_COUNT)
                    });
                }
                newcmd =
                    (*_trans_72_get_mut())[(newcmd) as usize];
                if ((newcmd as i32) == (FacingType_FACING_SE as i32)) {
                    (*cmd1) = ((-2_i32) as FacingType);
                    (*cmd2.postfix_inc()) = ((-2_i32) as FacingType);
                    continue 'loop_;
                }
                if (newcmd != 0) {
                    if ((((*cmd1) as i32) & (FacingType_FACING_NE as i32)) != 0) {
                        newdir = (unsafe {
                            Next_Direction_64(
                                (*cmd1),
                                if ((newcmd as i32) < (FacingType_FACING_N as i32)) {
                                    ((-1_i32) as FacingType)
                                } else {
                                    ((1) as FacingType)
                                },
                            )
                        });
                        if ((if ((newcmd as i32) < (0)) {
                            -(newcmd as i32)
                        } else {
                            (newcmd as i32)
                        }) == (1))
                        {
                            if ((unsafe {
                                let _cell: i16 = (unsafe { Adjacent_Cell_33(cell, newdir) });
                                let _face: FacingType = newdir;
                                FootClass::Passable_Cell(this, _cell, _face, -1_i32, threshhold)
                            }) != 0)
                            {
                                (*cmd2) = newdir;
                                (*cmd1) = newdir;
                            }
                            cell = (unsafe { Adjacent_Cell_33(cell, (*cmd1)) });
                            cmd2.postfix_inc();
                            continue 'loop_;
                        }
                    } else {
                        newdir = (unsafe { Next_Direction_64((*cmd1), newcmd) });
                    }
                    (*cmd2) = newdir;
                    (*cmd1) = ((-2_i32) as FacingType);
                    'loop__7: while (((*cmd1) as i32) == (((-2_i32) as FacingType) as i32))
                        && ((cmd1) != ((*path).Command))
                    {
                        cmd1.postfix_dec();
                    }
                    if (((*cmd1) as i32) != (((-2_i32) as FacingType) as i32)) {
                        cell = (unsafe {
                            Adjacent_Cell_33(
                                cell,
                                (unsafe { Next_Direction_64((*cmd1), FacingType_FACING_S) }),
                            )
                        });
                    } else {
                        cell = (*path).Start;
                    }
                    continue 'loop_;
                }
                cell = (unsafe { Adjacent_Cell_33(cell, (*cmd1)) });
                cmd2.postfix_inc();
            }
        }
        cmd1 = (*path).Command;
        cmd2 = (*path).Command;
        cell = (*path).Start;
        (*path).Cost = 0;
        (*path).Length = 0;
        'loop_: while (((*cmd2) as i32) != (FacingType_FACING_NONE as i32)) {
            if (((*cmd2) as i32) != (((-2_i32) as FacingType) as i32)) {
                cell = (unsafe { Adjacent_Cell_33(cell, (*cmd2)) });
                (*path).Cost +=
                    (unsafe { FootClass::Passable_Cell(this, cell, (*cmd2), -1_i32, threshhold) });
                (*path).Length.postfix_inc();
                (*cmd1.postfix_inc()) = (*cmd2);
            }
            cmd2.postfix_inc();
        }
        (*path).Length.postfix_inc();
        (*cmd1) = FacingType_FACING_NONE;
        return ((*path).Length);
    }
pub unsafe fn Safety_Point(
        this: *mut Self,
        mut src: i16,
        mut dst: i16,
        mut start: i32,
        mut max: i32,
    ) -> i16 {
        let mut dir: FacingType = (0 as c_char);
        let mut next: i16 = 0_i16;
        let mut lp: i32 = 0_i32;
        dir = (unsafe {
            let _f1: FacingType =
                ((((unsafe { Dir_Facing_32((unsafe { Direction_31((src), (dst)) })) }) as i32)
                    ^ (4)) as FacingType);
            operator_sub_3(_f1, 1)
        });
        {
            let mut dist: i32 = start;
            'loop_: while ((dist) < (max)) {
                'for_body: {
                    next = dst;
                    lp = 0;
                    'loop__8: while ((lp) < (dist)) {
                        'for_body_2: {
                            next = (unsafe { Adjacent_Cell_33(next, dir) });
                        }
                        lp.postfix_inc();
                    }
                    if (((dir as i32) & (1)) != 0) {
                        lp = 0;
                        'loop__9: while ((lp) < ((dist) << (1))) {
                            'for_body_3: {
                                next = (unsafe {
                                    Adjacent_Cell_33(
                                        next,
                                        (unsafe {
                                            let _f1: FacingType = dir;
                                            operator_add_1(_f1, 3)
                                        }),
                                    )
                                });
                                if !((unsafe {
                                    FootClass::Can_Enter_Cell(
                                        (this).cast_const(),
                                        next,
                                        FacingType_FACING_NONE,
                                    )
                                }) != 0)
                                {
                                    return (next);
                                }
                            }
                            lp.postfix_inc();
                        }
                    } else {
                        lp = 0;
                        'loop__10: while ((lp) < (dist)) {
                            'for_body_4: {
                                next = (unsafe {
                                    Adjacent_Cell_33(
                                        next,
                                        (unsafe {
                                            let _f1: FacingType = dir;
                                            operator_add_1(_f1, 2)
                                        }),
                                    )
                                });
                                if !((unsafe {
                                    FootClass::Can_Enter_Cell(
                                        (this).cast_const(),
                                        next,
                                        FacingType_FACING_NONE,
                                    )
                                }) != 0)
                                {
                                    return (next);
                                }
                            }
                            lp.postfix_inc();
                        }
                        lp = 0;
                        'loop__11: while ((lp) < (dist)) {
                            'for_body_5: {
                                next = (unsafe {
                                    Adjacent_Cell_33(
                                        next,
                                        (unsafe {
                                            let _f1: FacingType = dir;
                                            operator_add_1(_f1, 4)
                                        }),
                                    )
                                });
                                if !((unsafe {
                                    FootClass::Can_Enter_Cell(
                                        (this).cast_const(),
                                        next,
                                        FacingType_FACING_NONE,
                                    )
                                }) != 0)
                                {
                                    return (next);
                                }
                            }
                            lp.postfix_inc();
                        }
                    }
                }
                dist.postfix_inc();
            }
        }
        return ((-1_i32) as i16);
    }
pub unsafe fn Passable_Cell(
        this: *mut Self,
        mut cell: i16,
        mut face: FacingType,
        mut threat: i32,
        mut threshhold: MoveType,
    ) -> i32 {
        let mut move_: MoveType =
            (unsafe { FootClass::Can_Enter_Cell((this).cast_const(), cell, face) });
        if ((move_ as i32) < (MoveType_MOVE_MOVING_BLOCK as i32))
            && ((unsafe { FootClass::Distance((this).cast_const(), (cell as u32)) }) > (1))
        {
            threshhold = MoveType_MOVE_MOVING_BLOCK;
        }
        if ((move_ as i32) > (threshhold as i32)) {
            return (0);
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_51)) as i32)
            == (GameType_GAME_NORMAL as i32))
        {
            if ((threat) != (-1_i32)) {
                if ((unsafe {
                    MapClass::Cell_Distance(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_36)),
                        cell,
                        (*DestLocation_68_get_mut()),
                    )
                }) > (5))
                {
                    if ((unsafe {
                        MapClass::Cell_Threat(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_36)),
                            cell,
                            (unsafe { FootClass::Owner((this).cast_const()) }),
                        )
                    }) > (threat))
                    {
                        return (0);
                    }
                }
            }
        };
        return ((*_value_73_get_mut())[(move_) as usize]);
    }
pub unsafe fn Debug_Draw_Map(
        this: *mut Self,
        mut txt: *mut c_char,
        mut start: i16,
        mut dest: i16,
        mut pause: bool,
    ) {
        if (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Find_Path_38)))
            || (!(*DrawPath_61_get_mut()))
        {
            return;
        }
        if pause {
            (unsafe { Get_Key_Num_60() });
        }
        let mut page: *mut GraphicViewPortClass = (unsafe {
            Set_Logic_Page_57(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_52)))
        });
        (unsafe {
            GraphicViewPortClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_53)),
            )
        });
        (unsafe {
            Fancy_Text_Print_59(
                (txt).cast_const(),
                160,
                0,
                (anon_37_WHITE as i32),
                (anon_37_BLACK as i32),
                ((2) | (256)),
                Box::new([]),
            )
        });
        {
            let mut x: i32 = 0;
            'loop_: while ((x) < (64)) {
                'for_body: {
                    {
                        let mut y: i32 = 0;
                        'loop__12: while ((y) < (64)) {
                            'for_body_6: {
                                let mut color: i32 = 0;
                                'switch: {
                                    match {
                                        ((unsafe {
                                            FootClass::Can_Enter_Cell(
                                                (this).cast_const(),
                                                ((((y) << (6)) + (x)) as i16),
                                                FacingType_FACING_NONE,
                                            )
                                        }) as i32)
                                    } {
                                        __v if __v == (MoveType_MOVE_OK as i32) => {
                                            color = (anon_37_GREEN as i32);
                                            break 'switch;
                                        }
                                        __v if __v == (MoveType_MOVE_MOVING_BLOCK as i32) => {
                                            color = (anon_37_LTGREEN as i32);
                                            break 'switch;
                                        }
                                        __v if __v == (MoveType_MOVE_DESTROYABLE as i32) => {
                                            color = (anon_37_YELLOW as i32);
                                            break 'switch;
                                        }
                                        __v if __v == (MoveType_MOVE_TEMP as i32) => {
                                            color = (anon_37_BROWN as i32);
                                            break 'switch;
                                        }
                                        _ => {
                                            color = (anon_37_RED as i32);
                                            break 'switch;
                                        }
                                    }
                                };
                                if ((((((y) << (6)) + (x)) as i16) as i32) == (start as i32)) {
                                    color = (anon_37_LTBLUE as i32);
                                }
                                if ((((((y) << (6)) + (x)) as i16) as i32) == (dest as i32)) {
                                    color = (anon_37_BLUE as i32);
                                }
                                (unsafe {
                                    Fat_Put_Pixel_58(
                                        ((64) + ((x) * (3))),
                                        ((8) + ((y) * (3))),
                                        color,
                                        3,
                                        &mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut SeenBuff_52,
                                        )),
                                    )
                                });
                            }
                            y.postfix_inc();
                        }
                    }
                }
                x.postfix_inc();
            }
        }
        (unsafe { Set_Logic_Page_56(page) });
    }
pub unsafe fn Debug_Draw_Path(this: *mut Self, mut path: *mut PathType) {
        if !(!(path).is_null()) {
            return;
        }
        let mut list: *mut FacingType = (*path).Command;
        let mut pos: i16 = (*path).Start;
        {
            let mut idx: i32 = 0;
            'loop_: while ((idx) < ((*path).Length)) {
                'for_body: {
                    pos = (unsafe { Adjacent_Cell_33(pos, (*list.postfix_inc())) });
                    (unsafe { Draw_Cell_Point_63(pos, true, -1_i32, 0) });
                }
                idx.postfix_inc();
            }
        }
    }
}
impl Default for FootClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FootClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawPath_61_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawPath_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawPath_61_SyncCell<T> {}
unsafe impl<T> Send for DrawPath_61_SyncCell<T> {}

unsafe fn __static_init_DrawPath_61() -> DrawPath_61_SyncCell<bool> {
    DrawPath_61_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static DrawPath_61: std::sync::OnceLock<DrawPath_61_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawPath_61_get() -> &'static bool {
    &DrawPath_61.get_or_init(|| unsafe { __static_init_DrawPath_61() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawPath_61_get_mut() -> &'static mut bool {
    let cell = DrawPath_61.get_or_init(|| unsafe { __static_init_DrawPath_61() });
    &mut (*(cell as *const DrawPath_61_SyncCell<bool> as *mut DrawPath_61_SyncCell<bool>)).0
}
pub unsafe fn Opposite_62(mut face: FacingType) -> FacingType {
    return (((face as i32) ^ (4)) as FacingType);
}
pub unsafe fn Draw_Cell_Point_63(
    mut cell: i16,
    mut passable: bool,
    mut threat_stage: i32,
    mut overide: i32,
) {
    if (*DrawPath_61_get_mut()) {
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Find_Path_38)) {
            let mut x: i32 = 0_i32;
            let mut y: i32 = 0_i32;
            if (unsafe {
                MapClass::Coord_To_Pixel(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_36)),
                    (unsafe { Cell_Coord_25(cell) }),
                    &mut x,
                    &mut y,
                )
            }) {
                if ((threat_stage) > (2)) {
                    (unsafe {
                        GraphicViewPortClass::Put_Pixel(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_52)),
                            x,
                            y,
                            (if (passable) {
                                anon_37_LTGREEN
                            } else {
                                anon_37_RED
                            } as i32),
                        )
                    });
                } else {
                    (unsafe {
                        GraphicViewPortClass::Put_Pixel(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_52)),
                            x,
                            y,
                            if (passable) {
                                ((9) + (threat_stage))
                            } else {
                                (anon_37_RED as i32)
                            },
                        )
                    });
                }
            }
        } else {
            let mut x: i32 = ((cell as i32) & (63));
            let mut y: i32 = ((cell as i32) / (64));
            if !(overide != 0) {
                (unsafe {
                    GraphicViewPortClass::Put_Pixel(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_52)),
                        (((64) + ((x) * (3))) + (1)),
                        (((8) + ((y) * (3))) + (1)),
                        (if (passable) {
                            anon_37_WHITE
                        } else {
                            anon_37_BLACK
                        } as i32),
                    )
                });
            } else {
                (unsafe {
                    GraphicViewPortClass::Put_Pixel(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_52)),
                        (((64) + ((x) * (3))) + (1)),
                        (((8) + ((y) * (3))) + (1)),
                        overide,
                    )
                });
            }
        }
    }
}
pub unsafe fn Next_Direction_64(mut facing: FacingType, mut dir: FacingType) -> FacingType {
    facing = (unsafe {
        let _f1: FacingType = facing;
        operator_add_0(_f1, dir)
    });
    return (facing);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MainOverlap_65_SyncCell<T>(T);
impl<T> std::ops::Deref for MainOverlap_65_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MainOverlap_65_SyncCell<T> {}
unsafe impl<T> Send for MainOverlap_65_SyncCell<T> {}

unsafe fn __static_init_MainOverlap_65() -> MainOverlap_65_SyncCell<[u32; 128]> {
    MainOverlap_65_SyncCell(unsafe {  [0_u32; 128] 
    })
}

/// The static, initialised exactly once.
pub static MainOverlap_65: std::sync::OnceLock<MainOverlap_65_SyncCell<[u32; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MainOverlap_65_get() -> &'static [u32; 128] {
    &MainOverlap_65.get_or_init(|| unsafe { __static_init_MainOverlap_65() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MainOverlap_65_get_mut() -> &'static mut [u32; 128] {
    let cell = MainOverlap_65.get_or_init(|| unsafe { __static_init_MainOverlap_65() });
    &mut (*(cell as *const MainOverlap_65_SyncCell<[u32; 128]> as *mut MainOverlap_65_SyncCell<[u32; 128]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LeftOverlap_66_SyncCell<T>(T);
impl<T> std::ops::Deref for LeftOverlap_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LeftOverlap_66_SyncCell<T> {}
unsafe impl<T> Send for LeftOverlap_66_SyncCell<T> {}

unsafe fn __static_init_LeftOverlap_66() -> LeftOverlap_66_SyncCell<[u32; 128]> {
    LeftOverlap_66_SyncCell(unsafe {  [0_u32; 128] 
    })
}

/// The static, initialised exactly once.
pub static LeftOverlap_66: std::sync::OnceLock<LeftOverlap_66_SyncCell<[u32; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LeftOverlap_66_get() -> &'static [u32; 128] {
    &LeftOverlap_66.get_or_init(|| unsafe { __static_init_LeftOverlap_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LeftOverlap_66_get_mut() -> &'static mut [u32; 128] {
    let cell = LeftOverlap_66.get_or_init(|| unsafe { __static_init_LeftOverlap_66() });
    &mut (*(cell as *const LeftOverlap_66_SyncCell<[u32; 128]> as *mut LeftOverlap_66_SyncCell<[u32; 128]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RightOverlap_67_SyncCell<T>(T);
impl<T> std::ops::Deref for RightOverlap_67_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RightOverlap_67_SyncCell<T> {}
unsafe impl<T> Send for RightOverlap_67_SyncCell<T> {}

unsafe fn __static_init_RightOverlap_67() -> RightOverlap_67_SyncCell<[u32; 128]> {
    RightOverlap_67_SyncCell(unsafe {  [0_u32; 128] 
    })
}

/// The static, initialised exactly once.
pub static RightOverlap_67: std::sync::OnceLock<RightOverlap_67_SyncCell<[u32; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RightOverlap_67_get() -> &'static [u32; 128] {
    &RightOverlap_67.get_or_init(|| unsafe { __static_init_RightOverlap_67() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RightOverlap_67_get_mut() -> &'static mut [u32; 128] {
    let cell = RightOverlap_67.get_or_init(|| unsafe { __static_init_RightOverlap_67() });
    &mut (*(cell as *const RightOverlap_67_SyncCell<[u32; 128]> as *mut RightOverlap_67_SyncCell<[u32; 128]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DestLocation_68_SyncCell<T>(T);
impl<T> std::ops::Deref for DestLocation_68_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DestLocation_68_SyncCell<T> {}
unsafe impl<T> Send for DestLocation_68_SyncCell<T> {}

unsafe fn __static_init_DestLocation_68() -> DestLocation_68_SyncCell<i16> {
    DestLocation_68_SyncCell(unsafe {  0_i16 
    })
}

/// The static, initialised exactly once.
pub static DestLocation_68: std::sync::OnceLock<DestLocation_68_SyncCell<i16>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DestLocation_68_get() -> &'static i16 {
    &DestLocation_68.get_or_init(|| unsafe { __static_init_DestLocation_68() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DestLocation_68_get_mut() -> &'static mut i16 {
    let cell = DestLocation_68.get_or_init(|| unsafe { __static_init_DestLocation_68() });
    &mut (*(cell as *const DestLocation_68_SyncCell<i16> as *mut DestLocation_68_SyncCell<i16>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StartLocation_69_SyncCell<T>(T);
impl<T> std::ops::Deref for StartLocation_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StartLocation_69_SyncCell<T> {}
unsafe impl<T> Send for StartLocation_69_SyncCell<T> {}

unsafe fn __static_init_StartLocation_69() -> StartLocation_69_SyncCell<i16> {
    StartLocation_69_SyncCell(unsafe {  0_i16 
    })
}

/// The static, initialised exactly once.
pub static StartLocation_69: std::sync::OnceLock<StartLocation_69_SyncCell<i16>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StartLocation_69_get() -> &'static i16 {
    &StartLocation_69.get_or_init(|| unsafe { __static_init_StartLocation_69() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StartLocation_69_get_mut() -> &'static mut i16 {
    let cell = StartLocation_69.get_or_init(|| unsafe { __static_init_StartLocation_69() });
    &mut (*(cell as *const StartLocation_69_SyncCell<i16> as *mut StartLocation_69_SyncCell<i16>)).0
}
pub unsafe fn Point_Relative_To_Line_70(
    mut x: i32,
    mut z: i32,
    mut x1: i32,
    mut z1: i32,
    mut x2: i32,
    mut z2: i32,
) -> i32 {
    return ((((x as i32) - (x2 as i32)) * ((z1 as i32) - (z2 as i32)))
        - (((z as i32) - (z2 as i32)) * ((x1 as i32) - (x2 as i32))));
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct path_71_SyncCell<T>(T);
impl<T> std::ops::Deref for path_71_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for path_71_SyncCell<T> {}
unsafe impl<T> Send for path_71_SyncCell<T> {}

unsafe fn __static_init_path_71() -> path_71_SyncCell<PathType> {
    path_71_SyncCell(unsafe {  <PathType>::default() 
    })
}

/// The static, initialised exactly once.
pub static path_71: std::sync::OnceLock<path_71_SyncCell<PathType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn path_71_get() -> &'static PathType {
    &path_71.get_or_init(|| unsafe { __static_init_path_71() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn path_71_get_mut() -> &'static mut PathType {
    let cell = path_71.get_or_init(|| unsafe { __static_init_path_71() });
    &mut (*(cell as *const path_71_SyncCell<PathType> as *mut path_71_SyncCell<PathType>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _trans_72_SyncCell<T>(T);
impl<T> std::ops::Deref for _trans_72_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _trans_72_SyncCell<T> {}
unsafe impl<T> Send for _trans_72_SyncCell<T> {}

unsafe fn __static_init__trans_72() -> _trans_72_SyncCell<[FacingType; 8]> {
    _trans_72_SyncCell(unsafe { 
    [
        ((0) as FacingType),
        ((0) as FacingType),
        ((1) as FacingType),
        ((2) as FacingType),
        ((3) as FacingType),
        ((-2_i32) as FacingType),
        ((-1_i32) as FacingType),
        ((0) as FacingType),
    ]

    })
}

/// The static, initialised exactly once.
pub static _trans_72: std::sync::OnceLock<_trans_72_SyncCell<[FacingType; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _trans_72_get() -> &'static [FacingType; 8] {
    &_trans_72.get_or_init(|| unsafe { __static_init__trans_72() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _trans_72_get_mut() -> &'static mut [FacingType; 8] {
    let cell = _trans_72.get_or_init(|| unsafe { __static_init__trans_72() });
    &mut (*(cell as *const _trans_72_SyncCell<[FacingType; 8]> as *mut _trans_72_SyncCell<[FacingType; 8]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _value_73_SyncCell<T>(T);
impl<T> std::ops::Deref for _value_73_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _value_73_SyncCell<T> {}
unsafe impl<T> Send for _value_73_SyncCell<T> {}

unsafe fn __static_init__value_73() -> _value_73_SyncCell<[i32; 6]> {
    _value_73_SyncCell(unsafe {  [1, 1, 3, 8, 10, 0] 
    })
}

/// The static, initialised exactly once.
pub static _value_73: std::sync::OnceLock<_value_73_SyncCell<[i32; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _value_73_get() -> &'static [i32; 6] {
    &_value_73.get_or_init(|| unsafe { __static_init__value_73() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _value_73_get_mut() -> &'static mut [i32; 6] {
    let cell = _value_73.get_or_init(|| unsafe { __static_init__value_73() });
    &mut (*(cell as *const _value_73_SyncCell<[i32; 6]> as *mut _value_73_SyncCell<[i32; 6]>)).0
}

pub unsafe fn __cpp2rust_init_globals() {
    *DrawPath_61_get();
    *MainOverlap_65_get();
    *LeftOverlap_66_get();
    *RightOverlap_67_get();
    *DestLocation_68_get();
    *StartLocation_69_get();
}

// -- Stub state, defined here (the C++ side is cpp/extracted/findpath_td/
// -- findpathstub.cpp, which is not a translation unit). Field for field
// -- identical to the shipped-body stub. The names carry cpp2rust's
// -- numeric suffixes for this TU order; the asserts in main() pin them.
pub static mut AdjacentCell_7: std::cell::LazyCell<[i16; 8]> =
    std::cell::LazyCell::new(|| [-64, -63, 1, 65, 64, 63, -1, -65]);
pub static mut CNC_Findpath_BenchBegins_8: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_BenchEnds_9: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_CanEnterTable_11: std::cell::LazyCell<[u8; 4096]> =
    std::cell::LazyCell::new(|| [0; 4096]);
pub static mut CNC_Findpath_UseCanEnterTable_12: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut CNC_Findpath_DefaultMove_13: std::cell::LazyCell<u8> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_RiskValue_14: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_OwnerValue_15: std::cell::LazyCell<HousesType> =
    std::cell::LazyCell::new(|| HousesType_HOUSE_NONE);
pub static mut CNC_Findpath_ThreatTable_16: std::cell::LazyCell<[i32; 4096]> =
    std::cell::LazyCell::new(|| [0; 4096]);
pub static mut CNC_Findpath_UseThreatTable_17: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut CNC_Findpath_DefaultThreat_18: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_SelectedValue_19: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut PathCount_10: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Session_33: std::cell::LazyCell<SessionClass> =
    std::cell::LazyCell::new(|| SessionClass::default());
pub static mut CNC_Findpath_FlagRedrawCalls_35: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Map_36: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| MapClass::default());
pub static mut Debug_Find_Path_38: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut CNC_Findpath_KeyNumValue_39: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_PutPixelCalls_40: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_LastPutPixelX_41: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_LastPutPixelY_42: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_LastPutPixelColor_43: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_ClearCalls_44: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_FatPutPixelCalls_45: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_LastFatColor_46: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_FancyCalls_47: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_LastFancyFlags_48: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_GetKeyNumCalls_49: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_SetLogicPageCalls_50: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut GameToPlay_51: std::cell::LazyCell<GameType> =
    std::cell::LazyCell::new(|| GameType_GAME_NORMAL);
pub static mut SeenBuff_52: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| GraphicViewPortClass { Width: 320, Height: 200 });
pub static mut VisiblePage_53: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| GraphicViewPortClass { Width: 320, Height: 200 });
// cpp2rust lowers the stub's variadic Fancy_Text_Print to a VaArg slice;
// the only variadic call site passes one i32, so i64 covers it.
pub type VaArg = i64;
pub static mut LogicPagePtr_55: std::cell::LazyCell<*mut GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        &raw mut *std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_53)
    });
