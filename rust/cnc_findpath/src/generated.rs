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
pub type GameType = u32;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_MODEM: GameType = 1;
pub const GameType_GAME_NULL_MODEM: GameType = 2;
pub const GameType_GAME_IPX: GameType = 3;
pub const GameType_GAME_INTERNET: GameType = 4;
pub const GameType_GAME_SKIRMISH: GameType = 5;
pub const GameType_GAME_TEN: GameType = 6;
pub const GameType_GAME_MPATH: GameType = 7;
pub const GameType_GAME_GLYPHX_MULTIPLAYER: GameType = 8;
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
pub unsafe fn BStart_19(mut type_: BenchType) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_BenchBegins_8)).postfix_inc();
}
pub unsafe fn BEnd_20(mut type_: BenchType) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_BenchEnds_9)).postfix_inc();
}
pub unsafe fn Mem_Copy_21(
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
pub unsafe fn Cell_X_22(mut cell: i16) -> i32 {
    return ((cell as i32) & (127));
}
pub unsafe fn Cell_Y_23(mut cell: i16) -> i32 {
    return (((cell as i32) >> (7)) & (127));
}
pub unsafe fn Cell_Coord_24(mut cell: i16) -> u32 {
    let mut coord: u32 = (((256) / (2)) as u32);
    coord |= ((((unsafe { Cell_X_22(cell) }) & (255)) as u32) << (8));
    coord |= ((((256) / (2)) as u32) << (16));
    coord |= ((((unsafe { Cell_Y_23(cell) }) & (255)) as u32) << (24));
    return (coord);
}
pub unsafe fn Coord_Cell_25(mut coord: u32) -> i16 {
    return (((((coord) >> (8)) & (255_u32)) | ((((coord) >> (24)) & (255_u32)) << (7))) as i16);
}
pub unsafe fn Coord_X_26(mut coord: u32) -> i32 {
    return (((coord) & (65535_u32)) as i32);
}
pub unsafe fn Coord_Y_27(mut coord: u32) -> i32 {
    return ((((coord) >> (16)) & (65535_u32)) as i32);
}
pub unsafe fn Distance_28(mut coord1: u32, mut coord2: u32) -> i32 {
    let mut diff1: i32 = 0_i32;
    let mut diff2: i32 = 0_i32;
    diff1 = ((unsafe { Coord_Y_27(coord1) }) - (unsafe { Coord_Y_27(coord2) }));
    if ((diff1) < (0)) {
        diff1 = -diff1;
    }
    diff2 = ((unsafe { Coord_X_26(coord1) }) - (unsafe { Coord_X_26(coord2) }));
    if ((diff2) < (0)) {
        diff2 = -diff2;
    }
    if ((diff1) > (diff2)) {
        return (((diff1 as u32).wrapping_add(((diff2 as u32).wrapping_div(2_u32)))) as i32);
    }
    return (((diff2 as u32).wrapping_add(((diff1 as u32).wrapping_div(2_u32)))) as i32);
}
pub unsafe fn Desired_Facing8_29(mut x1: i32, mut y1: i32, mut x2: i32, mut y2: i32) -> DirType {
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
pub unsafe fn Direction_30(mut cell1: i16, mut cell2: i16) -> DirType {
    return (unsafe {
        let _x1: i32 = (unsafe { Cell_X_22(cell1) });
        let _y1: i32 = (unsafe { Cell_Y_23(cell1) });
        let _x2: i32 = (unsafe { Cell_X_22(cell2) });
        let _y2: i32 = (unsafe { Cell_Y_23(cell2) });
        Desired_Facing8_29(_x1, _y1, _x2, _y2)
    });
}
pub unsafe fn Dir_Facing_31(mut facing: DirType) -> FacingType {
    return (((((((facing as i32) + (16)) as u8) as i32) & (255)) >> (5)) as FacingType);
}
pub unsafe fn Adjacent_Cell_32(mut cell: i16, mut dir: FacingType) -> i16 {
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
            if ((idx) < (((128) * (128)) as u32)) {
                return ((*std::cell::LazyCell::force_mut(
                    &mut *&raw mut CNC_Findpath_ThreatTable_16,
                ))[(idx) as usize]);
            }
        }
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_DefaultThreat_18));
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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FootClass {
    pub Coord: u32,
    pub Team: *mut TeamClass,
}
impl FootClass {
pub unsafe fn Distance(this: *const Self, mut coord: u32) -> i32 {
        return (unsafe { Distance_28((*this).Coord, coord) });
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
            if ((idx) < (((128) * (128)) as u32)) {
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
            (unsafe { Adjacent_Cell_32((*cell), (unsafe { Opposite_35(curr_dir) })) });
        let mut idx: i32 = (*path).Length;
        let mut list: *mut FacingType =
            (&mut (*(*path).Command.offset(((idx) - (1)) as isize)) as *mut FacingType);
        let mut checkx: i32 = 0_i32;
        let mut checky: i32 = 0_i32;
        let mut last_was_line: i32 = (false as i32);
        'loop_: while (idx != 0) {
            checkx = (unsafe { Cell_X_22(curr_pos) });
            checky = (unsafe { Cell_Y_23(curr_pos) });
            if (!((unsafe { Point_Relative_To_Line_42(checkx, checky, sx, sy, dx, dy) }) != 0))
                || (last_was_line != 0)
            {
                if (((curr_dir as i32) & (1)) != 0)
                    && ((curr_pos as i32) != ((*path).LastFixup as i32))
                {
                    (*cell) = curr_pos;
                    (*dir) = (*(list.offset(-((1) as isize))));
                    (*path).Length = idx;
                    (*path).LastFixup = curr_pos;
                    return (true);
                }
                last_was_line = (!(last_was_line != 0) as i32);
            }
            (*path).Cost -=
                (unsafe { FootClass::Passable_Cell(this, curr_pos, (*list), -1_i32, threshhold) });
            (*(*path).Overlap.offset(((curr_pos as i32) >> (5)) as isize)) &=
                (!((1) << ((curr_pos as i32) & (31))) as u32);
            curr_dir = (*list.postfix_dec());
            curr_pos = (unsafe { Adjacent_Cell_32(curr_pos, (unsafe { Opposite_35(curr_dir) })) });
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
        let mut bit: i32 = ((cell as i32) & (31));
        if (((*(*path).Overlap.offset((pos) as isize)) & (((1) << (bit)) as u32)) != 0) {
            if (((*(*path).Command.offset((((*path).Length) - (1)) as isize)) as i32)
                == ((unsafe { Opposite_35(dir) }) as i32))
            {
                let mut pos: i16 =
                    (unsafe { Adjacent_Cell_32(cell, (unsafe { Opposite_35(dir) })) });
                (*(*path).Overlap.offset(((pos as i32) >> (5)) as isize)) &=
                    (!((1) << ((pos as i32) & (31))) as u32);
                (*path).Length.postfix_dec();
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
                        pos = (unsafe { Adjacent_Cell_32(pos, (*list)) });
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
                    pos = (unsafe { Adjacent_Cell_32(pos, (*list)) });
                    (*path).Cost -= (unsafe {
                        FootClass::Passable_Cell(this, pos, (*list), -1_i32, threshhold)
                    });
                    (*(*path).Overlap.offset(((pos as i32) >> (5)) as isize)) &=
                        (!((1) << ((pos as i32) & (31))) as u32);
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
                source = (unsafe { Coord_Cell_25((*this).Coord) });
                left = false;
                right = false;
                pleft = <PathType>::default();
                pright = <PathType>::default();
                threat = 0;
                threat_stage = 0;
                if !(!(final_moves).is_null()) {
                    return std::ptr::null_mut();
                }
                (unsafe { BStart_19(BenchType_BENCH_FINDPATH) });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PathCount_10)).postfix_inc();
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
                (*StartLocation_41_get_mut()) = source;
                (*DestLocation_40_get_mut()) = dest;
                (*path_43_get_mut()).Start = source;
                (*path_43_get_mut()).Cost = 0;
                (*path_43_get_mut()).Length = 0;
                (*path_43_get_mut()).Command = final_moves;
                (*(*path_43_get_mut())
                    .Command
                    .offset((0) as isize)) = FacingType_FACING_NONE;
                (*path_43_get_mut()).Overlap =
                    (*MainOverlap_37_get_mut()).as_mut_ptr();
                (*path_43_get_mut()).LastOverlap =
                    (-1_i32 as i16);
                (*path_43_get_mut()).LastFixup =
                    (-1_i32 as i16);
                {
                    let mut __tmp_1 = {
                        ((*path_43_get_mut()).Overlap
                            as *mut c_void)
                    };
                    let mut byte_0 = __tmp_1 as *mut u8;
                    for offset in 0..::std::mem::size_of::<[u32; 512]>() {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    __tmp_1
                };
                (*(*path_43_get_mut())
                    .Overlap
                    .offset(((source as i32) >> (5)) as isize)) |=
                    (((1) << ((source as i32) & (31))) as u32);
                startcell = source;
                maxlen.postfix_dec();
                'findpath_outer: while (((*path_43_get_mut()).Length)
                    < (maxlen))
                {
                    crate::goto_block!({
                        '__entry_2: {}
                        'top_of_list: loop {
                            if ((startcell as i32) == (dest as i32)) {
                                break 'findpath_outer;
                            }
                            direction = (unsafe {
                                Dir_Facing_31((unsafe { Direction_30((startcell), (dest)) }))
                            });
                            next = (unsafe { Adjacent_Cell_32(startcell, direction) });
                            cost = (unsafe {
                                FootClass::Passable_Cell(this, next, direction, threat, threshhold)
                            });
                            if (cost != 0) {
                                (unsafe {
                                    FootClass::Register_Cell(
                                        this,
                                        (&raw mut (*path_43_get_mut())
                                            as *mut PathType),
                                        next,
                                        direction,
                                        cost,
                                        threshhold,
                                    )
                                });
                            } else {
                                if ((next as i32) == (dest as i32)) {
                                    break 'findpath_outer;
                                }
                                {
                                    let mut limiter: i32 = 0;
                                    'loop__2: while ((limiter) < (5)) {
                                        'for_body: {
                                            'loop__3: while true {
                                                newdir = (unsafe {
                                                    Dir_Facing_31(
                                                        (unsafe { Direction_30((next), (dest)) }),
                                                    )
                                                });
                                                next = (unsafe { Adjacent_Cell_32(next, newdir) });
                                                if ((unsafe {
                                                    FootClass::Passable_Cell(
                                                        this,
                                                        next,
                                                        FacingType_FACING_NONE,
                                                        threat,
                                                        threshhold,
                                                    )
                                                }) != 0)
                                                {
                                                    break;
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
                                                Mem_Copy_21(
                                                    ((&raw mut (*path_43_get_mut())
                                                        as *mut PathType)
                                                        as *const c_void),
                                                    ((&mut pleft as *mut PathType)
                                                        as *mut c_void),
                                                    (::std::mem::size_of::<PathType>() as u32),
                                                )
                                            });
                                            pleft.Command =
                                                (&mut moves_left[(0) as usize] as *mut FacingType);
                                            pleft.Overlap = (*LeftOverlap_38_get_mut())
                                            .as_mut_ptr();
                                            (unsafe {
                                                let _source: *const c_void =
                                                    ((*path_43_get_mut())
                                                    .Command
                                                        as *const c_void);
                                                let _dest: *mut c_void =
                                                    (pleft.Command as *mut c_void);
                                                let _bytes: u32 = ((*path_43_get_mut())
                                                .Length
                                                    as u32);
                                                Mem_Copy_21(_source, _dest, _bytes)
                                            });
                                            (unsafe {
                                                let _source: *const c_void =
                                                    ((*path_43_get_mut())
                                                    .Overlap
                                                        as *const c_void);
                                                let _dest: *mut c_void =
                                                    (pleft.Overlap as *mut c_void);
                                                Mem_Copy_21(
                                                    _source,
                                                    _dest,
                                                    (::std::mem::size_of::<[u32; 512]>() as u32),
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
                                            (unsafe {
                                                Mem_Copy_21(
                                                    ((&raw mut (*path_43_get_mut())
                                                        as *mut PathType)
                                                        as *const c_void),
                                                    ((&mut pright as *mut PathType)
                                                        as *mut c_void),
                                                    (::std::mem::size_of::<PathType>() as u32),
                                                )
                                            });
                                            pright.Command =
                                                (&mut moves_right[(0) as usize] as *mut FacingType);
                                            pright.Overlap = (*RightOverlap_39_get_mut())
                                            .as_mut_ptr();
                                            (unsafe {
                                                let _source: *const c_void =
                                                    ((*path_43_get_mut())
                                                    .Command
                                                        as *const c_void);
                                                let _dest: *mut c_void =
                                                    (pright.Command as *mut c_void);
                                                let _bytes: u32 = ((*path_43_get_mut())
                                                .Length
                                                    as u32);
                                                Mem_Copy_21(_source, _dest, _bytes)
                                            });
                                            (unsafe {
                                                let _source: *const c_void =
                                                    ((*path_43_get_mut())
                                                    .Overlap
                                                        as *const c_void);
                                                let _dest: *mut c_void =
                                                    (pright.Overlap as *mut c_void);
                                                Mem_Copy_21(
                                                    _source,
                                                    _dest,
                                                    (::std::mem::size_of::<[u32; 512]>() as u32),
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
                                                    Dir_Facing_31(
                                                        (unsafe { Direction_30((next), (dest)) }),
                                                    )
                                                });
                                                next = (unsafe { Adjacent_Cell_32(next, newdir) });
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
                                            ((&mut (*(*path_43_get_mut())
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
                                        if ::std::mem::size_of::<[u32; 512]>() != 0 {
                                            ::std::ptr::copy_nonoverlapping(
                                                __tmp_3,
                                                __tmp_2,
                                                ::std::mem::size_of::<[u32; 512]>(),
                                            )
                                        }
                                        __tmp_2
                                    };
                                    {
                                        let mut __tmp_4 = {
                                            ((&mut (*(*path_43_get_mut())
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
                                        let mut __tmp_6 = {
                                            (len as usize).wrapping_mul(
                                                (::std::mem::size_of::<FacingType>() as usize),
                                            )
                                        };
                                        if __tmp_6 != 0 {
                                            ::std::ptr::copy_nonoverlapping(
                                                __tmp_5, __tmp_4, __tmp_6,
                                            )
                                        }
                                        __tmp_4
                                    };
                                    (*path_43_get_mut())
                                        .Length = len;
                                    (*path_43_get_mut())
                                        .Cost = (*which).Cost;
                                    (*path_43_get_mut())
                                        .LastOverlap = (-1_i32 as i16);
                                    (*path_43_get_mut())
                                        .LastFixup = (-1_i32 as i16);
                                } else {
                                    break 'findpath_outer;
                                }
                            }
                            startcell = next;
                            if (((*path_43_get_mut()).Length) >= (maxlen)) { break; }
                        }
                    });
                }
            }
            'end_of_list: loop {
                if (((*path_43_get_mut()).Length) < (maxlen)) {
                    (*(*path_43_get_mut())
                        .Command
                        .offset(
                            ((*path_43_get_mut())
                                .Length
                                .postfix_inc()) as isize,
                        )) = FacingType_FACING_NONE;
                }
                (unsafe {
                    FootClass::Optimize_Moves(
                        this,
                        (&raw mut (*path_43_get_mut())
                            as *mut PathType),
                        threshhold,
                    )
                });
                (unsafe { BEnd_20(BenchType_BENCH_FINDPATH) });
                return (&raw mut (*path_43_get_mut())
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
        mut _a6: i32,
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
        startx = (unsafe { Cell_X_22(start) });
        starty = (unsafe { Cell_Y_23(start) });
        targetx = (unsafe { Cell_X_22(target) });
        targety = (unsafe { Cell_Y_23(target) });
        if !(!(path).is_null()) {
            return (false);
        }
        (*path).LastOverlap = (-1_i32 as i16);
        (*path).LastFixup = (-1_i32 as i16);
        newdir = (unsafe { Next_Direction_36(olddir, search) });
        oldcell = start;
        newcell = (unsafe { Adjacent_Cell_32(oldcell, newdir) });
        'loop_: while (((*path).Length) < (max_cells)) {
            newdir = olddir;
            'loop__5: while true {
                let mut forcefail: bool = false;
                forcefail = false;
                newdir = (unsafe { Next_Direction_36(newdir, search) });
                if (((newdir as i32) & (FacingType_FACING_NE as i32)) != 0) {
                    let mut checkcell: i16 = 0_i16;
                    checkcell = (unsafe {
                        Adjacent_Cell_32(oldcell, (unsafe { Next_Direction_36(newdir, search) }))
                    });
                    if ((checkcell as i32) == (target as i32)) {
                        cost = (unsafe {
                            FootClass::Passable_Cell(
                                this,
                                checkcell,
                                (unsafe { Next_Direction_36(newdir, search) }),
                                threat,
                                threshhold,
                            )
                        });
                        if (cost != 0) {
                            newdir = (unsafe { Next_Direction_36(newdir, search) });
                            newcell = (unsafe { Adjacent_Cell_32(oldcell, newdir) });
                            break;
                        }
                    }
                    checkcell = (unsafe { Adjacent_Cell_32(oldcell, newdir) });
                    let mut checkx: i32 = (unsafe { Cell_X_22(checkcell) });
                    let mut checky: i32 = (unsafe { Cell_Y_23(checkcell) });
                    let mut checkval: i32 = (unsafe {
                        Point_Relative_To_Line_42(checkx, checky, startx, starty, targetx, targety)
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
                newcell = (unsafe { Adjacent_Cell_32(oldcell, newdir) });
                if (!(forcefail))
                    && (({
                        cost = (unsafe {
                            FootClass::Passable_Cell(this, newcell, newdir, threat, threshhold)
                        });
                        cost
                    }) != (0))
                {
                    break;
                } else {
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
                        Next_Direction_36(newdir, (((search as i32) * (2)) as FacingType))
                    });
                }
                let mut newx: i32 = (unsafe { Cell_X_22(newcell) });
                let mut newy: i32 = (unsafe { Cell_Y_23(newcell) });
                let mut val: i32 = (unsafe {
                    Point_Relative_To_Line_42(newx, newy, startx, starty, targetx, targety)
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
                (unsafe { Next_Direction_36(newdir, (((-(search as i32)) * (3)) as FacingType)) });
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
        if (((*path).Length) == (0)) {
            return (0);
        }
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
                    (*_trans_44_get_mut())[(newcmd) as usize];
                if ((newcmd as i32) == (FacingType_FACING_SE as i32)) {
                    (*cmd1) = ((-2_i32) as FacingType);
                    (*cmd2.postfix_inc()) = ((-2_i32) as FacingType);
                    continue 'loop_;
                }
                if (newcmd != 0) {
                    if ((((*cmd1) as i32) & (FacingType_FACING_NE as i32)) != 0) {
                        newdir = (unsafe {
                            Next_Direction_36(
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
                                let _cell: i16 = (unsafe { Adjacent_Cell_32(cell, newdir) });
                                let _face: FacingType = newdir;
                                FootClass::Passable_Cell(this, _cell, _face, -1_i32, threshhold)
                            }) != 0)
                            {
                                (*cmd2) = newdir;
                                (*cmd1) = newdir;
                            }
                            cell = (unsafe { Adjacent_Cell_32(cell, (*cmd1)) });
                            cmd2.postfix_inc();
                            continue 'loop_;
                        }
                    } else {
                        newdir = (unsafe { Next_Direction_36((*cmd1), newcmd) });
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
                            Adjacent_Cell_32(
                                cell,
                                (unsafe { Next_Direction_36((*cmd1), FacingType_FACING_S) }),
                            )
                        });
                    } else {
                        cell = (*path).Start;
                    }
                    continue 'loop_;
                }
                cell = (unsafe { Adjacent_Cell_32(cell, (*cmd1)) });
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
                cell = (unsafe { Adjacent_Cell_32(cell, (*cmd2)) });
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
                ((((unsafe { Dir_Facing_31((unsafe { Direction_30((src), (dst)) })) }) as i32)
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
                            next = (unsafe { Adjacent_Cell_32(next, dir) });
                        }
                        lp.postfix_inc();
                    }
                    if (((dir as i32) & (1)) != 0) {
                        lp = 0;
                        'loop__9: while ((lp) < ((dist) << (1))) {
                            'for_body_3: {
                                next = (unsafe {
                                    Adjacent_Cell_32(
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
                                    Adjacent_Cell_32(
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
                                    Adjacent_Cell_32(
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
            && ((unsafe {
                FootClass::Distance((this).cast_const(), (unsafe { Cell_Coord_24(cell) }))
            }) > (256))
        {
            threshhold = MoveType_MOVE_MOVING_BLOCK;
        }
        if ((move_ as i32) > (threshhold as i32)) {
            return (0);
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_33)).Type as i32)
            == (GameType_GAME_NORMAL as i32))
        {
            if ((threat) != (-1_i32)) {
                if ((unsafe {
                    let _coord1: u32 = (unsafe { Cell_Coord_24(cell) });
                    let _coord2: u32 = (unsafe {
                        Cell_Coord_24(
                            (*DestLocation_40_get_mut()),
                        )
                    });
                    Distance_28(_coord1, _coord2)
                }) > ((5) * (256)))
                {
                    if ((unsafe {
                        MapClass::Cell_Threat(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_34)),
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
        return ((*_value_45_get_mut())[(move_) as usize]);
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
pub unsafe fn Opposite_35(mut face: FacingType) -> FacingType {
    return (((face as i32) ^ (4)) as FacingType);
}
pub unsafe fn Next_Direction_36(mut facing: FacingType, mut dir: FacingType) -> FacingType {
    facing = (unsafe {
        let _f1: FacingType = facing;
        operator_add_0(_f1, dir)
    });
    return (facing);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MainOverlap_37_SyncCell<T>(T);
impl<T> std::ops::Deref for MainOverlap_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MainOverlap_37_SyncCell<T> {}
unsafe impl<T> Send for MainOverlap_37_SyncCell<T> {}

unsafe fn __static_init_MainOverlap_37() -> MainOverlap_37_SyncCell<[u32; 512]> {
    MainOverlap_37_SyncCell(unsafe {  [0_u32; 512] 
    })
}

/// The static, initialised exactly once.
pub static MainOverlap_37: std::sync::OnceLock<MainOverlap_37_SyncCell<[u32; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MainOverlap_37_get() -> &'static [u32; 512] {
    &MainOverlap_37.get_or_init(|| unsafe { __static_init_MainOverlap_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MainOverlap_37_get_mut() -> &'static mut [u32; 512] {
    let cell = MainOverlap_37.get_or_init(|| unsafe { __static_init_MainOverlap_37() });
    &mut (*(cell as *const MainOverlap_37_SyncCell<[u32; 512]> as *mut MainOverlap_37_SyncCell<[u32; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LeftOverlap_38_SyncCell<T>(T);
impl<T> std::ops::Deref for LeftOverlap_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LeftOverlap_38_SyncCell<T> {}
unsafe impl<T> Send for LeftOverlap_38_SyncCell<T> {}

unsafe fn __static_init_LeftOverlap_38() -> LeftOverlap_38_SyncCell<[u32; 512]> {
    LeftOverlap_38_SyncCell(unsafe {  [0_u32; 512] 
    })
}

/// The static, initialised exactly once.
pub static LeftOverlap_38: std::sync::OnceLock<LeftOverlap_38_SyncCell<[u32; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LeftOverlap_38_get() -> &'static [u32; 512] {
    &LeftOverlap_38.get_or_init(|| unsafe { __static_init_LeftOverlap_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LeftOverlap_38_get_mut() -> &'static mut [u32; 512] {
    let cell = LeftOverlap_38.get_or_init(|| unsafe { __static_init_LeftOverlap_38() });
    &mut (*(cell as *const LeftOverlap_38_SyncCell<[u32; 512]> as *mut LeftOverlap_38_SyncCell<[u32; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RightOverlap_39_SyncCell<T>(T);
impl<T> std::ops::Deref for RightOverlap_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RightOverlap_39_SyncCell<T> {}
unsafe impl<T> Send for RightOverlap_39_SyncCell<T> {}

unsafe fn __static_init_RightOverlap_39() -> RightOverlap_39_SyncCell<[u32; 512]> {
    RightOverlap_39_SyncCell(unsafe {  [0_u32; 512] 
    })
}

/// The static, initialised exactly once.
pub static RightOverlap_39: std::sync::OnceLock<RightOverlap_39_SyncCell<[u32; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RightOverlap_39_get() -> &'static [u32; 512] {
    &RightOverlap_39.get_or_init(|| unsafe { __static_init_RightOverlap_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RightOverlap_39_get_mut() -> &'static mut [u32; 512] {
    let cell = RightOverlap_39.get_or_init(|| unsafe { __static_init_RightOverlap_39() });
    &mut (*(cell as *const RightOverlap_39_SyncCell<[u32; 512]> as *mut RightOverlap_39_SyncCell<[u32; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DestLocation_40_SyncCell<T>(T);
impl<T> std::ops::Deref for DestLocation_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DestLocation_40_SyncCell<T> {}
unsafe impl<T> Send for DestLocation_40_SyncCell<T> {}

unsafe fn __static_init_DestLocation_40() -> DestLocation_40_SyncCell<i16> {
    DestLocation_40_SyncCell(unsafe {  0_i16 
    })
}

/// The static, initialised exactly once.
pub static DestLocation_40: std::sync::OnceLock<DestLocation_40_SyncCell<i16>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DestLocation_40_get() -> &'static i16 {
    &DestLocation_40.get_or_init(|| unsafe { __static_init_DestLocation_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DestLocation_40_get_mut() -> &'static mut i16 {
    let cell = DestLocation_40.get_or_init(|| unsafe { __static_init_DestLocation_40() });
    &mut (*(cell as *const DestLocation_40_SyncCell<i16> as *mut DestLocation_40_SyncCell<i16>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StartLocation_41_SyncCell<T>(T);
impl<T> std::ops::Deref for StartLocation_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StartLocation_41_SyncCell<T> {}
unsafe impl<T> Send for StartLocation_41_SyncCell<T> {}

unsafe fn __static_init_StartLocation_41() -> StartLocation_41_SyncCell<i16> {
    StartLocation_41_SyncCell(unsafe {  0_i16 
    })
}

/// The static, initialised exactly once.
pub static StartLocation_41: std::sync::OnceLock<StartLocation_41_SyncCell<i16>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StartLocation_41_get() -> &'static i16 {
    &StartLocation_41.get_or_init(|| unsafe { __static_init_StartLocation_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StartLocation_41_get_mut() -> &'static mut i16 {
    let cell = StartLocation_41.get_or_init(|| unsafe { __static_init_StartLocation_41() });
    &mut (*(cell as *const StartLocation_41_SyncCell<i16> as *mut StartLocation_41_SyncCell<i16>)).0
}
pub unsafe fn Point_Relative_To_Line_42(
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
struct path_43_SyncCell<T>(T);
impl<T> std::ops::Deref for path_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for path_43_SyncCell<T> {}
unsafe impl<T> Send for path_43_SyncCell<T> {}

unsafe fn __static_init_path_43() -> path_43_SyncCell<PathType> {
    path_43_SyncCell(unsafe {  <PathType>::default() 
    })
}

/// The static, initialised exactly once.
pub static path_43: std::sync::OnceLock<path_43_SyncCell<PathType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn path_43_get() -> &'static PathType {
    &path_43.get_or_init(|| unsafe { __static_init_path_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn path_43_get_mut() -> &'static mut PathType {
    let cell = path_43.get_or_init(|| unsafe { __static_init_path_43() });
    &mut (*(cell as *const path_43_SyncCell<PathType> as *mut path_43_SyncCell<PathType>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _trans_44_SyncCell<T>(T);
impl<T> std::ops::Deref for _trans_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _trans_44_SyncCell<T> {}
unsafe impl<T> Send for _trans_44_SyncCell<T> {}

unsafe fn __static_init__trans_44() -> _trans_44_SyncCell<[FacingType; 8]> {
    _trans_44_SyncCell(unsafe { 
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
pub static _trans_44: std::sync::OnceLock<_trans_44_SyncCell<[FacingType; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _trans_44_get() -> &'static [FacingType; 8] {
    &_trans_44.get_or_init(|| unsafe { __static_init__trans_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _trans_44_get_mut() -> &'static mut [FacingType; 8] {
    let cell = _trans_44.get_or_init(|| unsafe { __static_init__trans_44() });
    &mut (*(cell as *const _trans_44_SyncCell<[FacingType; 8]> as *mut _trans_44_SyncCell<[FacingType; 8]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _value_45_SyncCell<T>(T);
impl<T> std::ops::Deref for _value_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _value_45_SyncCell<T> {}
unsafe impl<T> Send for _value_45_SyncCell<T> {}

unsafe fn __static_init__value_45() -> _value_45_SyncCell<[i32; 6]> {
    _value_45_SyncCell(unsafe {  [1, 1, 3, 8, 10, 0] 
    })
}

/// The static, initialised exactly once.
pub static _value_45: std::sync::OnceLock<_value_45_SyncCell<[i32; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _value_45_get() -> &'static [i32; 6] {
    &_value_45.get_or_init(|| unsafe { __static_init__value_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _value_45_get_mut() -> &'static mut [i32; 6] {
    let cell = _value_45.get_or_init(|| unsafe { __static_init__value_45() });
    &mut (*(cell as *const _value_45_SyncCell<[i32; 6]> as *mut _value_45_SyncCell<[i32; 6]>)).0
}
pub unsafe fn __cpp2rust_init_globals() {
    *MainOverlap_37_get();
    *LeftOverlap_38_get();
    *RightOverlap_39_get();
    *DestLocation_40_get();
    *StartLocation_41_get();
}

// -- Stub state, defined here (the C++ side is cpp/extracted/findpath/
// -- findpathstub.cpp, which is not a translation unit). Field for field
// -- identical to the shipped-body stub. The names carry cpp2rust's
// -- numeric suffixes for this TU order; the asserts in main() pin them.
pub static mut AdjacentCell_7: std::cell::LazyCell<[i16; 8]> =
    std::cell::LazyCell::new(|| [-128, -127, 1, 129, 128, 127, -1, -129]);
pub static mut CNC_Findpath_BenchBegins_8: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_BenchEnds_9: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut PathCount_10: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_CanEnterTable_11: std::cell::LazyCell<[u8; 16384]> =
    std::cell::LazyCell::new(|| [0; 16384]);
pub static mut CNC_Findpath_UseCanEnterTable_12: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut CNC_Findpath_DefaultMove_13: std::cell::LazyCell<u8> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_RiskValue_14: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_OwnerValue_15: std::cell::LazyCell<i8> =
    std::cell::LazyCell::new(|| -1);
pub static mut CNC_Findpath_ThreatTable_16: std::cell::LazyCell<[i32; 16384]> =
    std::cell::LazyCell::new(|| [0; 16384]);
pub static mut CNC_Findpath_UseThreatTable_17: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut CNC_Findpath_DefaultThreat_18: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Session_33: std::cell::LazyCell<SessionClass> =
    std::cell::LazyCell::new(|| SessionClass::default());
pub static mut Map_34: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| MapClass::default());
